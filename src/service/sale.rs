use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        db_role::DbRole,
        errors::ApiError,
        venta::{VentaCompleta, VentaPost, VentaPut, VentaResumen},
    },
    service::sale_details::detalles_de,
    traits::crud,
};

macro_rules! resumen {
    ($tail:literal) => {
        concat!(
            "SELECT id, created_at, estado, sucursal, cliente, total, id_cliente, id_sucursal \
             FROM v_venta_resumen ",
            $tail
        )
    };
}

const LECTURA: &[DbRole] = &[DbRole::Ventas, DbRole::Gerente, DbRole::Ceo];

async fn resumen_por_id(s: &mut Session, id: Uuid) -> Result<Option<VentaResumen>, ApiError> {
    Ok(sqlx::query_as(resumen!("WHERE id = $1"))
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?)
}

impl crud::Get for VentaResumen {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let rows: Vec<Self> = sqlx::query_as(resumen!("ORDER BY created_at DESC"))
            .fetch_all(&mut *s.tx)
            .await?;
        Ok(Json(rows))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        s.require(LECTURA)?;
        resumen_por_id(&mut s, id)
            .await?
            .map(Json)
            .ok_or(ApiError::NotFound)
    }
}

/// GET /clientes/{id}/ventas : historial de un cliente
impl crud::Filter for VentaResumen {
    async fn filter_many(
        mut s: Session,
        Path(id_cliente): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let rows: Vec<Self> =
            sqlx::query_as(resumen!("WHERE id_cliente = $1 ORDER BY created_at DESC"))
                .bind(id_cliente)
                .fetch_all(&mut *s.tx)
                .await?;
        Ok(Json(rows))
    }
}

impl crud::Post for VentaResumen {
    type Input = VentaPost;
    type Output = VentaCompleta;

    /// Crea la venta y TODOS sus detalles en una sola transacción.
    /// El precio de cada renglón lo fija el trigger `fijar_precio_detalle`.
    async fn post_one(
        mut s: Session,
        Json(p): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;

        if p.detalles.is_empty() {
            return Err(ApiError::BadRequest);
        }
        // exactamente uno de servicio / paquete y cantidad > 0
        for d in &p.detalles {
            if d.id_servicio.is_some() == d.id_paquete.is_some() || d.cantidad <= 0 {
                return Err(ApiError::BadRequest);
            }
        }

        // Si no mandan sucursal se usa la del usuario (Ventas). El CEO debe mandarla.
        // Un usuario de Ventas que mande otra sucursal choca con el RLS (403).
        let venta_id: Uuid = sqlx::query_scalar(
            "INSERT INTO venta (id_cliente, id_sucursal)
             VALUES ($1, COALESCE($2, sucursal_actual()))
             RETURNING id",
        )
        .bind(p.id_cliente) // el trigger valida que sea CLIENTE
        .bind(p.id_sucursal)
        .fetch_one(&mut *s.tx)
        .await?;

        for d in &p.detalles {
            sqlx::query(
                "INSERT INTO detalles_venta (id_venta, id_servicio, id_paquete, cantidad)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(venta_id)
            .bind(d.id_servicio)
            .bind(d.id_paquete)
            .bind(d.cantidad)
            .execute(&mut *s.tx)
            .await?; // servicio/paquete inexistente -> 400
        }

        let venta = resumen_por_id(&mut s, venta_id)
            .await?
            .ok_or(ApiError::NotFound)?;
        let detalles = detalles_de(&mut s, venta_id).await?;
        s.commit().await?;
        Ok(Json(VentaCompleta { venta, detalles }))
    }
}

impl crud::Update for VentaResumen {
    type Input = VentaPut;
    type Output = Self;

    /// Solo se cambia el estado (PENDIENTE / REALIZADO / CANCELADO).
    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(p): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(LECTURA)?;

        let actual: Option<String> = sqlx::query_scalar("SELECT estado FROM venta WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *s.tx)
            .await?;
        let actual = actual.ok_or(ApiError::NotFound)?;

        // Ventas solo toca pendientes (lo exige también el RLS)
        if s.role == DbRole::Ventas && actual != "PENDIENTE" {
            return Err(ApiError::Conflict);
        }

        // REALIZADO sin detalles -> el trigger lanza check_violation -> 400
        let updated: Option<Uuid> =
            sqlx::query_scalar("UPDATE venta SET estado = $1 WHERE id = $2 RETURNING id")
                .bind(p.estado.to_string())
                .bind(id)
                .fetch_optional(&mut *s.tx)
                .await?;
        let updated = updated.ok_or(ApiError::NotFound)?;

        let res = resumen_por_id(&mut s, updated)
            .await?
            .ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Delete for VentaResumen {
    /// Borra la venta; sus renglones se eliminan por ON DELETE CASCADE.
    /// Una venta REALIZADA solo la puede borrar el CEO.
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(LECTURA)?;

        let estado: Option<String> = sqlx::query_scalar("SELECT estado FROM venta WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *s.tx)
            .await?;
        match estado {
            None => return Err(ApiError::NotFound),
            Some(e) if e == "REALIZADO" && s.role != DbRole::Ceo => {
                return Err(ApiError::Conflict);
            }
            _ => {}
        }

        let res = sqlx::query("DELETE FROM venta WHERE id = $1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?;

        if res.rows_affected() == 0 {
            return Err(ApiError::NotFound);
        }
        s.commit().await?;
        Ok(StatusCode::NO_CONTENT)
    }
}

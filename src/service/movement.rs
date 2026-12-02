use axum::{Json, extract::Path, http::StatusCode};
use bigdecimal::BigDecimal;
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        db_role::DbRole,
        errors::ApiError,
        movimientos::{MovimientoCatalogo, MovimientoInterno, MovimientoPost, MovimientoPut},
    },
    traits::crud,
};

macro_rules! movimiento {
    ($tail:literal) => {
        concat!(
            "SELECT id, created_at AS fecha, sucursal, area, movimiento, tipo, costo, motivo \
             FROM v_movimiento_detalle ",
            $tail
        )
    };
}

const LECTURA: &[DbRole] = &[DbRole::Contaduria, DbRole::Gerente, DbRole::Ceo];
const ESCRITURA: &[DbRole] = &[DbRole::Contaduria, DbRole::Ceo];

fn validar(costo: &BigDecimal, motivo: &str) -> Result<(), ApiError> {
    let motivo = motivo.trim();
    if *costo <= BigDecimal::from(0) || motivo.is_empty() || motivo.chars().count() > 64 {
        return Err(ApiError::BadRequest);
    }
    Ok(())
}

async fn por_id(s: &mut Session, id: Uuid) -> Result<Option<MovimientoInterno>, ApiError> {
    Ok(sqlx::query_as(movimiento!("WHERE id = $1"))
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?)
}

/// GET /movimientos/sucursal/{id}
impl crud::Filter for MovimientoInterno {
    async fn filter_many(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let res: Vec<Self> =
            sqlx::query_as(movimiento!("WHERE sucursal = $1 ORDER BY created_at DESC"))
                .bind(id)
                .fetch_all(&mut *s.tx)
                .await?;
        Ok(Json(res))
    }
}

impl crud::Get for MovimientoInterno {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let res: Vec<Self> = sqlx::query_as(movimiento!("ORDER BY created_at DESC"))
            .fetch_all(&mut *s.tx)
            .await?;
        Ok(Json(res))
    }

    async fn get_one(_s: Session, Path(_id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        Err(ApiError::NotFound)
    }
}

impl crud::Post for MovimientoInterno {
    type Input = MovimientoPost;
    type Output = Self;

    async fn post_one(
        mut s: Session,
        Json(p): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(ESCRITURA)?;
        validar(&p.costo, &p.motivo)?;

        // Un área de otra sucursal (o inexistente) es rechazada por el RLS -> 403
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO movimiento_interno (id_area, id_movimiento, costo, motivo)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(p.id_area)
        .bind(p.id_movimiento)
        .bind(p.costo)
        .bind(p.motivo.trim())
        .fetch_one(&mut *s.tx)
        .await?;

        let res = por_id(&mut s, id).await?.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Update for MovimientoInterno {
    type Input = MovimientoPut;
    type Output = Self;

    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(p): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(ESCRITURA)?;
        validar(&p.costo, &p.motivo)?;

        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE movimiento_interno SET costo = $1, motivo = $2 WHERE id = $3 RETURNING id",
        )
        .bind(p.costo)
        .bind(p.motivo.trim())
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?;
        let updated = updated.ok_or(ApiError::NotFound)?;

        let res = por_id(&mut s, updated).await?.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Delete for MovimientoInterno {
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(ESCRITURA)?;
        let res = sqlx::query("DELETE FROM movimiento_interno WHERE id = $1")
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

/// Catálogo de tipos de movimiento (solo lectura), necesario para poblar `id_movimiento`
impl crud::Get for MovimientoCatalogo {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let rows: Vec<Self> =
            sqlx::query_as("SELECT id, nombre, tipo FROM movimiento_catalogo ORDER BY nombre")
                .fetch_all(&mut *s.tx)
                .await?;
        Ok(Json(rows))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        s.require(LECTURA)?;
        let row: Option<Self> =
            sqlx::query_as("SELECT id, nombre, tipo FROM movimiento_catalogo WHERE id = $1")
                .bind(id as Uuid)
                .fetch_optional(&mut *s.tx)
                .await?;
        row.map(Json).ok_or(ApiError::NotFound)
    }
}

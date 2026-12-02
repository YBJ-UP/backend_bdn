use axum::{Json, extract::Path, http::StatusCode};
use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, errors::ApiError},
};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ServicioEnPaquete {
    pub id: Uuid,
    pub nombre: String,
    pub descripcion: String,
    pub precio: BigDecimal,
    pub paquete: Uuid,
}

#[derive(Debug, Deserialize)]
pub struct ContenidoPost {
    pub id_servicio: Uuid,
}

const LECTURA: &[DbRole] = &[DbRole::Ventas, DbRole::Gerente, DbRole::Ceo];

async fn listar(s: &mut Session, id_paquete: Uuid) -> Result<Vec<ServicioEnPaquete>, ApiError> {
    Ok(sqlx::query_as(
        "SELECT id, nombre, descripcion, precio, paquete
         FROM v_contenido_paquete WHERE paquete = $1 ORDER BY nombre",
    )
    .bind(id_paquete)
    .fetch_all(&mut *s.tx)
    .await?)
}

/// GET /paquetes/{id}/servicios
pub async fn list(
    mut s: Session,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<ServicioEnPaquete>>, ApiError> {
    s.require(LECTURA)?;
    Ok(Json(listar(&mut s, id).await?))
}

/// POST /paquetes/{id}/servicios   body: { "id_servicio": "<uuid>" }
pub async fn add(
    mut s: Session,
    Path(id): Path<Uuid>,
    Json(p): Json<ContenidoPost>,
) -> Result<(StatusCode, Json<Vec<ServicioEnPaquete>>), ApiError> {
    s.require(&[DbRole::Ceo])?;

    let existen: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM paquete WHERE id = $1)
            AND EXISTS (SELECT 1 FROM servicio WHERE id = $2)",
    )
    .bind(id)
    .bind(p.id_servicio)
    .fetch_one(&mut *s.tx)
    .await?;
    if !existen {
        return Err(ApiError::NotFound);
    }

    // Relación ya existente -> 409 (PK compuesta)
    sqlx::query("INSERT INTO contenido_paquete (id_paquete, id_servicio) VALUES ($1, $2)")
        .bind(id)
        .bind(p.id_servicio)
        .execute(&mut *s.tx)
        .await?;

    let res = listar(&mut s, id).await?;
    s.commit().await?;
    Ok((StatusCode::CREATED, Json(res)))
}

/// DELETE /paquetes/{id}/servicios/{id_servicio}
pub async fn remove(
    mut s: Session,
    Path((id, id_servicio)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    s.require(&[DbRole::Ceo])?;

    let res =
        sqlx::query("DELETE FROM contenido_paquete WHERE id_paquete = $1 AND id_servicio = $2")
            .bind(id)
            .bind(id_servicio)
            .execute(&mut *s.tx)
            .await?;

    if res.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    s.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

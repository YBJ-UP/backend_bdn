use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        db_role::DbRole,
        errors::ApiError,
        sucursal::{Office, OfficePost, OfficeView},
    },
    traits::crud,
};

const LECTURA: &[DbRole] = &[DbRole::Gerente, DbRole::Rrhh, DbRole::Ceo];

impl crud::Get for OfficeView {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let res: Vec<Self> = sqlx::query_as(
            "SELECT id, nombre, ubicacion, gerente, areas FROM v_sucursal ORDER BY nombre",
        )
        .fetch_all(&mut *s.tx)
        .await?;
        Ok(Json(res))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        s.require(LECTURA)?;
        let res: Option<Self> = sqlx::query_as(
            "SELECT id, nombre, ubicacion, gerente, areas FROM v_sucursal WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?;
        res.map(Json).ok_or(ApiError::NotFound)
    }
}

impl crud::Post for Office {
    type Input = OfficePost;
    type Output = OfficePost;

    async fn post_one(
        mut s: Session,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(&[DbRole::Ceo])?;
        let res: Self::Output = sqlx::query_as(
            "INSERT INTO sucursal (nombre, ubicacion) VALUES ($1, $2)
             RETURNING id, nombre, ubicacion",
        )
        .bind(payload.nombre)
        .bind(payload.ubicacion)
        .fetch_one(&mut *s.tx)
        .await?;

        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Update for Office {
    type Input = OfficePost;
    type Output = OfficePost;

    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        // El gerente no tiene UPDATE sobre sucursal en la BD
        s.require(&[DbRole::Ceo])?;
        let res: Option<Self::Output> = sqlx::query_as(
            "UPDATE sucursal SET nombre = $1, ubicacion = $2 WHERE id = $3
             RETURNING id, nombre, ubicacion",
        )
        .bind(payload.nombre)
        .bind(payload.ubicacion)
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?;

        let res = res.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

// Para sucursales vacías
impl crud::Delete for Office {
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(&[DbRole::Ceo])?;

        let areas: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM area WHERE id_sucursal = $1")
            .bind(id)
            .fetch_one(&mut *s.tx)
            .await?;
        if areas > 0 {
            return Err(ApiError::Conflict);
        }

        let res = sqlx::query("DELETE FROM sucursal WHERE id = $1")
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

/// DELETE /sucursales/{id}/cascade
/// Elimina cada área de la sucursal y luego la sucursal, todo en una transacción.
/// Si un área tiene empleados o movimientos, o la sucursal tiene ventas o gerente,
/// la FK falla, se devuelve 409 y no se borra nada.
pub async fn delete_with_areas(
    mut s: Session,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    s.require(&[DbRole::Ceo])?;

    sqlx::query("DELETE FROM area WHERE id_sucursal = $1")
        .bind(id)
        .execute(&mut *s.tx)
        .await?;

    let res = sqlx::query("DELETE FROM sucursal WHERE id = $1")
        .bind(id)
        .execute(&mut *s.tx)
        .await?;

    if res.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }
    s.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

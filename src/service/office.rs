use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        db_role::DbRole,
        errors::ApiError,
        sucursal::{Office, OfficeView},
    },
    traits::crud,
};

impl crud::Get for OfficeView {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Gerente, DbRole::Ceo])?;
        let res: Vec<Self> = sqlx::query_as("SELECT * FROM v_sucursal_area")
            .fetch_all(&mut *s.tx)
            .await?;

        Ok(Json(res))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        let res: Self = sqlx::query_as("SELECT * FROM v_sucursal_area WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *s.tx)
            .await?;

        Ok(Json(res))
    }
}

impl crud::Post for Office {
    type Input = Self;
    type Output = Self;
    async fn post_one(mut s: Session, Json(payload): Json<Self>) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Ceo])?;
        let res = sqlx::query_as("INSERT INTO sucursal (nombre, ubicacion) VALUES ($1, $2) RETURNING id, nombre, ubicacion")
            .bind(payload.nombre)
            .bind(payload.ubicacion)
            .fetch_one(&mut *s.tx)
            .await?;

        Ok(Json(res))
    }
}

impl crud::Update for Office {
    type Input = Self;
    type Output = Self;
    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self>,
    ) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Gerente, DbRole::Ceo])?;
        // Verificación de que la fila que se quiere buscar sí exista
        // Si no se hace esto retorna 500, cosa que no es intuitiva
        // No quiero tener que ponerle esto a las demás
        if sqlx::query("SELECT * FROM sucursal WHERE id=$1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?
            .rows_affected()
            == 0
        {
            return Err(ApiError::NotFound);
        }
        let res = sqlx::query_as(
            "UPDATE sucursal SET nombre = $1, ubicacion = $2 WHERE id = $3 RETURNING *",
        )
        .bind(payload.nombre)
        .bind(payload.ubicacion)
        .bind(id)
        .fetch_one(&mut *s.tx)
        .await?;

        Ok(Json(res))
    }
}

impl crud::Delete for Office {
    async fn delete_one(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<axum::http::StatusCode, ApiError> {
        s.require(&[DbRole::Ceo])?;
        let res = sqlx::query("DELETE FROM sucursal WHERE id=$1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?;

        if res.rows_affected() == 0 {
            Err(ApiError::NotFound)
        } else {
            Ok(StatusCode::NO_CONTENT)
        }
    }
}

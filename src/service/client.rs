use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    ApiError, crud,
    handlers::session::Session,
    model::{db_role::DbRole, usuario::Cliente},
};

impl crud::Get for Cliente {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let rows: Vec<Self> = sqlx::query_as("SELECT id, nombre, correo, telefono FROM v_cliente")
            .fetch_all(&mut *s.tx)
            .await?;

        Ok(Json(rows))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        let client: Option<Self> =
            sqlx::query_as("SELECT id, nombre, correo, telefono FROM v_cliente WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut *s.tx)
                .await?;

        match client {
            None => Err(ApiError::NotFound),
            Some(c) => Ok(Json(c)),
        }
    }
}

impl crud::Post for Cliente {
    type Input = Self;
    type Output = Self;
    async fn post_one(
        mut s: Session,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        let res: Self = sqlx::query_as(
            "INSERT INTO usuario (nombre, correo, telefono, id_rol) VALUES ($1, $2, $3, 6) RETURNING id, nombre, correo, telefono",
        )
        .bind(payload.nombre)
        .bind(payload.correo)
        .bind(payload.telefono)
        .fetch_one(&mut *s.tx)
        .await?;

        Ok(Json(res))
    }
}

impl crud::Update for Cliente {
    type Input = Self;
    type Output = Self;
    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self>,
    ) -> Result<Json<Self>, ApiError> {
        let res: Self = sqlx::query_as("UPDATE usuario SET nombre=$1, correo=$2, telefono=$3 WHERE id=$4 RETURNING id, nombre, correo, telefono")
                .bind(payload.nombre)
                .bind(payload.correo)
                .bind(payload.telefono)
                .bind(id)
                .fetch_one(&mut *s.tx)
                .await?;

        Ok(Json(res))
    }
}

impl crud::Delete for Cliente {
    async fn delete_one(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<axum::http::StatusCode, ApiError> {
        let res = sqlx::query("DELETE FROM usuario WHERE id=$1")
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

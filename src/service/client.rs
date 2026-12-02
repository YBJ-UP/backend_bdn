use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, errors::ApiError, usuario::Cliente},
    traits::crud,
};

const PERMITIDOS: &[DbRole] = &[DbRole::Ventas, DbRole::Ceo];

impl crud::Get for Cliente {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(PERMITIDOS)?;
        let rows: Vec<Self> =
            sqlx::query_as("SELECT id, nombre, correo, telefono FROM v_cliente ORDER BY nombre")
                .fetch_all(&mut *s.tx)
                .await?;
        Ok(Json(rows))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        s.require(PERMITIDOS)?;
        let client: Option<Self> =
            sqlx::query_as("SELECT id, nombre, correo, telefono FROM v_cliente WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut *s.tx)
                .await?;
        client.map(Json).ok_or(ApiError::NotFound)
    }
}

impl crud::Post for Cliente {
    type Input = Self;
    type Output = Self;

    async fn post_one(
        mut s: Session,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(PERMITIDOS)?;
        let res: Self = sqlx::query_as(
            "INSERT INTO usuario (nombre, correo, telefono, id_rol)
             VALUES ($1, $2, $3, (SELECT id FROM rol WHERE nombre = 'CLIENTE'))
             RETURNING id, nombre, correo, telefono",
        )
        .bind(payload.nombre)
        .bind(payload.correo)
        .bind(payload.telefono)
        .fetch_one(&mut *s.tx)
        .await?;

        s.commit().await?;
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
        s.require(PERMITIDOS)?;
        let res: Option<Self> = sqlx::query_as(
            "UPDATE usuario SET nombre = $1, correo = $2, telefono = $3
             WHERE id = $4
             RETURNING id, nombre, correo, telefono",
        )
        .bind(payload.nombre)
        .bind(payload.correo)
        .bind(payload.telefono)
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?;

        let res = res.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Delete for Cliente {
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(PERMITIDOS)?;
        // Un cliente con ventas devuelve 409 (FK venta.id_cliente)
        let res = sqlx::query("DELETE FROM usuario WHERE id = $1")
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

use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        db_role::DbRole,
        errors::ApiError,
        paquete::{Paquete, PaqueteView},
    },
    traits::crud,
};

impl crud::Get for PaqueteView {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res: Vec<Self> = sqlx::query_as("SELECT * FROM v_paquete_servicio")
            .fetch_all(&mut *s.tx)
            .await?;

        Ok(Json(res))
    }

    // No se implementa (o no veo razón para hacerlo)
    async fn get_one(
        _s: Session,
        Path(_id): Path<uuid::Uuid>,
    ) -> Result<axum::Json<Self>, ApiError> {
        Err(ApiError::NotFound)
    }
}

impl crud::Post for Paquete {
    type Input = Self;
    type Output = Self;
    async fn post_one(mut s: Session, Json(payload): Json<Self>) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res = sqlx::query_as(
            "INSERT INTO paquete (nombre, descripcion, precio) VALUES ($1, $2, $3) RETURNING id, nombre, descripcion, precio",
        )
        .bind(payload.nombre)
        .bind(payload.descripcion)
        .bind(payload.precio)
        .fetch_one(&mut *s.tx)
        .await?;

        s.tx.commit().await?;

        Ok(Json(res))
    }
}

impl crud::Update for Paquete {
    type Input = Self;
    type Output = Self;
    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self>,
    ) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        if sqlx::query("SELECT * FROM paquete WHERE id=$1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?
            .rows_affected()
            == 0
        {
            return Err(ApiError::NotFound);
        }
        let res: Self = sqlx::query_as("UPDATE paquete SET nombre = $1, descripcion = $2, precio = $3 WHERE id = $4 RETURNING id, nombre, descripcion, precio")
            .bind(payload.nombre)
            .bind(payload.descripcion)
            .bind(payload.precio)
            .bind(id)
            .fetch_one(&mut *s.tx)
            .await?;

        s.tx.commit().await?;

        Ok(Json(res))
    }
}

impl crud::Delete for Paquete {
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res = sqlx::query("DELETE FROM paquete WHERE id = $1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?;

        s.tx.commit().await?;

        if res.rows_affected() == 0 {
            Ok(StatusCode::NOT_FOUND)
        } else {
            Ok(StatusCode::NO_CONTENT)
        }
    }
}

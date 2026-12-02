use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, errors::ApiError, servicio::Servicio},
    traits::crud,
};

impl crud::Filter for Servicio {
    async fn filter_many(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res: Vec<Self> = sqlx::query_as(
            "SELECT id, nombre, descripcion, precio FROM v_contenido_paquete WHERE paquete=$1",
        )
        .bind(id)
        .fetch_all(&mut *s.tx)
        .await?;

        Ok(Json(res))
    }
}

impl crud::Get for Servicio {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res: Vec<Self> = sqlx::query_as("SELECT id, nombre, descripcion, precio FROM servicio")
            .fetch_all(&mut *s.tx)
            .await?;

        Ok(Json(res))
    }

    // NO implementado por el momento
    async fn get_one(_s: Session, _id: Path<Uuid>) -> Result<Json<Self>, ApiError> {
        Err(ApiError::NotFound)
    }
}

impl crud::Post for Servicio {
    type Input = Self;
    type Output = Self;
    async fn post_one(mut s: Session, Json(payload): Json<Self>) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res: Self = sqlx::query_as(
            "INSERT INTO servicio (nombre, descripcion, precio) VALUES ($1, $2, $3) RETURNING *",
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

impl crud::Update for Servicio {
    type Input = Self;
    type Output = Self;
    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self>,
    ) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        if sqlx::query("SELECT * FROM servicio WHERE id=$1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?
            .rows_affected()
            == 0
        {
            return Err(ApiError::NotFound);
        }
        let res: Self = sqlx::query_as("UPDATE servicio SET nombre = $1, descripcion = $2, precio = $3 WHERE id = $4 RETURNING *")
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

impl crud::Delete for Servicio {
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let res = sqlx::query("DELETE FROM servicio WHERE id = $1")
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

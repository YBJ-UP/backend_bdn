use axum::{Json, extract::Path};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, errors::ApiError, venta::Venta},
    traits::crud,
};

impl crud::Get for Venta {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let sales: Vec<Self> = sqlx::query_as(
            "SELECT id, created_at AS fecha, estado, sucursal, cliente, total FROM v_venta_resumen",
        )
        .fetch_all(&mut *s.tx)
        .await?;

        Ok(Json(sales))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let sale: Self = sqlx::query_as(
            "SELECT id, created_at AS fecha, estado, sucursal, cliente, total FROM v_venta_resumen WHERE id=$1"
        )
            .bind(id)
            .fetch_one(&mut *s.tx)
            .await?;

        Ok(Json(sale))
    }
}

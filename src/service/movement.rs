use axum::{Json, extract::Path};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, errors::ApiError, movimientos},
    traits::crud,
};

impl crud::Filter for movimientos::MovimientoInterno {
    async fn filter_many(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Contaduria, DbRole::Ceo])?;
        println!("aa");
        let res: Vec<Self> = sqlx::query_as("SELECT id, created_at as fecha, sucursal, area, movimiento, tipo, costo, motivo FROM v_movimiento_detalle WHERE sucursal=$1")
            .bind(id)
            .fetch_all(&mut *s.tx)
            .await?;

        Ok(Json(res))
    }
}

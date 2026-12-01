use axum::{Json, extract::Path};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, detalle_venta::DetalleVenta, errors::ApiError},
    traits::crud::Filter,
};

impl Filter for DetalleVenta {
    async fn filter_many(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Ventas, DbRole::Ceo])?;
        let details: Vec<Self> = sqlx::query_as("SELECT id, concepto, descripcion, tipo, cantidad, precio, subtotal FROM v_detalle_venta WHERE id_venta=$1")
            .bind(id)
            .fetch_all(&mut *s.tx)
            .await?;

        Ok(Json(details))
    }
}

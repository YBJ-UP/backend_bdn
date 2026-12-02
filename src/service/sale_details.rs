use axum::{Json, extract::Path};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{db_role::DbRole, detalle_venta::DetalleVenta, errors::ApiError},
    traits::crud::Filter,
};

const LECTURA: &[DbRole] = &[DbRole::Ventas, DbRole::Gerente, DbRole::Ceo];

macro_rules! detalle {
    ($tail:literal) => {
        concat!(
            "SELECT id, id_venta, concepto, descripcion, tipo, cantidad, precio, subtotal \
             FROM v_detalle_venta ",
            $tail
        )
    };
}

pub async fn detalles_de(s: &mut Session, id: Uuid) -> Result<Vec<DetalleVenta>, ApiError> {
    Ok(
        sqlx::query_as(detalle!("WHERE id_venta = $1 ORDER BY concepto"))
            .bind(id)
            .fetch_all(&mut *s.tx)
            .await?,
    )
}

/// GET /ventas/{id}/detalles : renglones de una venta
impl Filter for DetalleVenta {
    async fn filter_many(
        mut s: Session,
        Path(id_venta): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        Ok(Json(detalles_de(&mut s, id_venta).await?))
    }
}

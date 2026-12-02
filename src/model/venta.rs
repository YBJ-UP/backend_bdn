use bigdecimal::BigDecimal;
use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumString};
use time::PrimitiveDateTime;
use uuid::Uuid;

use crate::model::detalle_venta::{DetallePost, DetalleVenta};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct VentaResumen {
    pub id: Uuid,
    pub created_at: Option<PrimitiveDateTime>,
    pub estado: String,
    pub sucursal: String,
    pub cliente: String,
    pub total: BigDecimal,
    pub id_cliente: Uuid,
    pub id_sucursal: Uuid,
}

#[derive(Debug, Serialize)]
pub struct VentaCompleta {
    #[serde(flatten)]
    pub venta: VentaResumen,
    pub detalles: Vec<DetalleVenta>,
}

#[derive(Debug, Deserialize)]
pub struct VentaPost {
    pub id_cliente: Uuid,
    /// Opcional para Ventas (se usa su sucursal). Obligatorio para el CEO.
    pub id_sucursal: Option<Uuid>,
    pub detalles: Vec<DetallePost>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, EnumString, Display)]
#[strum(ascii_case_insensitive, serialize_all = "UPPERCASE")]
pub enum EstadoVenta {
    Cancelado,
    Pendiente,
    Realizado,
}

#[derive(Debug, Deserialize)]
pub struct VentaPut {
    pub estado: EstadoVenta,
}

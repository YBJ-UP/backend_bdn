use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use strum_macros::{Display, EnumString};
use uuid::Uuid;

// debería de haber una vista que combine las áreas y la sucursal
// Se debe filtrar desde la base de datos para que solo saque los empleados de cada área
#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Department {
    id: Uuid,
    nombre: String,
    supervisor: Option<String>,
    empleados: i64,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, EnumString, Display)]
#[strum(ascii_case_insensitive, serialize_all = "UPPERCASE")]
pub enum TipoArea {
    Rrhh,
    Ventas,
    Contaduria,
    #[default]
    Otro,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Area {
    pub id: Uuid,
    pub id_sucursal: Uuid,
    pub nombre: String,
    pub tipo: String,
}

#[derive(Debug, Deserialize)]
pub struct AreaPost {
    pub id_sucursal: Uuid,
    pub nombre: String,
    pub tipo: Option<TipoArea>,
}

#[derive(Debug, Deserialize)]
pub struct AreaPut {
    pub nombre: String,
    pub tipo: Option<TipoArea>,
}

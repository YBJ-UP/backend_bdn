use sqlx::PgPool;

use crate::model::errors::ApiError;
use crate::service::auth::AuthService;
use crate::traits::crud;

pub mod model {
    pub mod area;
    pub mod claims;
    pub mod db_role;
    pub mod detalle_venta;
    pub mod errors;
    pub mod keys;
    pub mod movimientos;
    pub mod paquete;
    pub mod servicio;
    pub mod sucursal;
    pub mod usuario;
    pub mod venta;
}

pub mod traits {
    pub mod crud;
}

pub mod utils {
    pub mod hash;
    pub mod time;
}

pub mod handlers {
    pub mod auth;
    pub mod password;
    pub mod session;
}

pub mod service {
    pub mod auth;
    pub mod client;
    pub mod department;
    pub mod employee;
    pub mod movement;
    pub mod office;
    pub mod pack;
    pub mod pack_content;
    pub mod sale;
    pub mod sale_details;
    pub mod servicio;
}

pub mod dto {
    pub mod auth_dto;
}

pub mod routes {
    pub mod auth;
    pub mod department;
    pub mod details;
    pub mod movements;
    pub mod office;
    pub mod packs;
    pub mod sale;
    pub mod services;
    pub mod user;
}

pub struct AppState {
    pub pg: PgPool,
    pub auth_service: AuthService,
}

pub mod router;

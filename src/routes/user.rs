use std::sync::Arc;

use axum::{
    Router,
    routing::{get, patch},
};

use crate::{
    AppState,
    handlers::password::update_password,
    model::usuario::{Cliente, Empleado},
    traits::crud::*,
};

pub fn user_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/employees",
            get(Empleado::get_many).post(Empleado::post_one),
        )
        .route(
            "/employees/{id}",
            get(Empleado::get_one)
                .patch(Empleado::update_one)
                .delete(Empleado::delete_one),
        )
        .route("/employees/{id}/password", patch(update_password))
        // separador
        .route("/clients", get(Cliente::get_many).post(Cliente::post_one))
        .route(
            "/clients/{id}",
            get(Cliente::get_one)
                .patch(Cliente::update_one)
                .delete(Cliente::delete_one),
        )
}

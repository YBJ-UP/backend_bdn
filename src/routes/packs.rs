use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get, patch},
};

use crate::{
    AppState,
    model::paquete::{Paquete, PaqueteView},
    service::pack_content,
    traits::crud::*,
};

pub fn pack_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/packs", get(PaqueteView::get_many).post(Paquete::post_one))
        .route(
            "/packs/{id}",
            patch(Paquete::update_one).delete(Paquete::delete_one),
        )
        // servicios que contiene un paquete
        .route(
            "/packs/{id}/services",
            get(pack_content::list).post(pack_content::add),
        )
        .route(
            "/packs/{id}/services/{service_id}",
            delete(pack_content::remove),
        )
}

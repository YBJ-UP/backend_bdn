use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{AppState, model::venta::VentaResumen, traits::crud::*};

pub fn sales_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/sales",
            get(VentaResumen::get_many).post(VentaResumen::post_one),
        )
        .route(
            "/sales/{id}",
            get(VentaResumen::get_one)
                .patch(VentaResumen::update_one)
                .delete(VentaResumen::delete_one),
        )
        .route("/clients/{id}/sales", get(VentaResumen::filter_many))
}

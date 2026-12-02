use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    AppState,
    model::movimientos::{MovimientoCatalogo, MovimientoInterno},
    traits::crud::*,
};

pub fn movement_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/movements",
            get(MovimientoInterno::get_many).post(MovimientoInterno::post_one),
        )
        .route("/movements/catalog", get(MovimientoCatalogo::get_many))
        .route(
            "/movements/office/{id}",
            get(MovimientoInterno::filter_many),
        )
        .route(
            "/movements/{id}",
            get(MovimientoInterno::get_one)
                .patch(MovimientoInterno::update_one)
                .delete(MovimientoInterno::delete_one),
        )
}

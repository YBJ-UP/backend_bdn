use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get},
};

use crate::{
    AppState,
    model::sucursal::{Office, OfficeView},
    service::office::delete_with_areas,
    traits::crud::*,
};

pub fn office_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/offices", get(OfficeView::get_many).post(Office::post_one))
        .route(
            "/offices/{id}",
            get(OfficeView::get_one)
                .patch(Office::update_one)
                .delete(Office::delete_one), // NO permite borrar áreas con cosas
        )
        .route("/offices/{id}/cascade", delete(delete_with_areas)) // borra el área con todoooo lo q
    // tenga
}

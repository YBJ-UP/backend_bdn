use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    AppState,
    model::area::{Area, Department},
    traits::crud::*,
};

pub fn department_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/departments", get(Area::get_many).post(Area::post_one))
        .route(
            "/departments/{id}",
            get(Area::get_one)
                .patch(Area::update_one)
                .delete(Area::delete_one),
        )
        .route("/offices/{id}/departments", get(Department::filter_many))
}

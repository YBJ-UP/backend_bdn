use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{AppState, routes};

pub fn create_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(|| async { "El servidor está activo." }))
        .merge(routes::auth::auth_routes())
        .merge(routes::user::user_routes())
        .merge(routes::sale::sales_routes())
        .merge(routes::details::details_routes())
        .merge(routes::office::office_routes())
        .merge(routes::department::department_routes())
        .merge(routes::movements::movement_routes())
        .merge(routes::packs::pack_routes())
        .merge(routes::services::service_routes())
}

use std::sync::Arc;

use axum::{Router, routing::post};

use crate::{AppState, handlers::auth::login};

pub fn auth_routes() -> Router<Arc<AppState>> {
    Router::new().route("/auth/login", post(login))
}

use axum::{Json, extract::Path, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{handlers::session::Session, model::errors::ApiError};

#[derive(Debug, Serialize, Deserialize)]
pub struct PwChange {
    old: String,
    new: String,
}

pub fn update_password(
    mut s: Session,
    Path(id): Path<Uuid>,
    Json(payload): Json<PwChange>,
) -> Result<StatusCode, ApiError> {
    Err(ApiError::WrongCredentials)
}

use std::sync::Arc;

use axum::{Json, extract::State};
use uuid::Uuid;

use crate::{
    AppState,
    dto::auth_dto::{AuthDto, LoginReqDto},
    model::errors::ApiError,
    utils::hash::verify_password,
};

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginReqDto>,
) -> Result<Json<AuthDto>, ApiError> {
    if payload.email.is_empty() || payload.password.is_empty() {
        return Err(ApiError::MissingCredentials);
    }

    let mut tx = state.pg.begin().await?;

    sqlx::query("SELECT set_config('role', 'rol_auth', true)")
        .execute(&mut *tx)
        .await?;

    let row: Option<(Uuid, String, String)> =
        sqlx::query_as("SELECT id, contrasena, estado FROM usuario WHERE correo = '$1'")
            .bind(&payload.email)
            .fetch_optional(&mut *tx)
            .await?
            .filter(|(_, _, estado)| estado == "ACTIVO");

    tx.commit().await?;
    println!("{:?}", row);

    let Some((id, pw_hash, _)) = row else {
        return Err(ApiError::WrongCredentials);
    };

    if verify_password(&payload.password, &pw_hash) {
        let token = state.auth_service.gen_token(&id)?;

        return Ok(Json(token));
    }

    Err(ApiError::WrongCredentials)
}

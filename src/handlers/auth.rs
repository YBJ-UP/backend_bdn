use std::sync::Arc;

use axum::{Json, extract::State};
use uuid::Uuid;

use crate::{
    AppState,
    dto::auth_dto::{AuthDto, LoginReqDto},
    model::{db_role::DbRole, errors::ApiError},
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

    let row: Option<(Uuid, Option<String>, String, String)> = sqlx::query_as(
        "SELECT u.id, u.contrasena, u.estado, r.nombre
         FROM usuario u JOIN rol r ON r.id = u.id_rol
         WHERE u.correo = $1",
    )
    .bind(&payload.email)
    .fetch_optional(&mut *tx)
    .await?;

    tx.commit().await?;

    let Some((id, Some(pw_hash), estado, rol)) = row else {
        return Err(ApiError::WrongCredentials);
    };

    // resolve_role solo da None con cliente o admin pq no se ha implementado ese aajsajsjsjaj
    if estado != "ACTIVO" || DbRole::resolve_role(&rol, None).is_none() {
        return Err(ApiError::WrongCredentials);
    }

    let password = payload.password;
    let ok = tokio::task::spawn_blocking(move || verify_password(&password, &pw_hash))
        .await
        .map_err(|_| ApiError::CreatedToken)?;

    if !ok {
        return Err(ApiError::WrongCredentials);
    }

    let token = state.auth_service.gen_token(&id)?;
    Ok(Json(token))
}

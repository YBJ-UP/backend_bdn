use axum::{Json, extract::Path, http::StatusCode};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::errors::ApiError,
    utils::hash::{hash_password, verify_password},
};

const MIN_LEN: usize = 8;
const MAX_LEN: usize = 128; // evita abusar de Argon2 con entradas enormes

#[derive(Debug, Deserialize)]
pub struct PwChange {
    pub old: String,
    pub new: String,
}

/// PUT /usuarios/{id}/password
pub async fn update_password(
    mut s: Session,
    Path(id): Path<Uuid>,
    Json(p): Json<PwChange>,
) -> Result<StatusCode, ApiError> {
    if id != s.user_id {
        return Err(ApiError::WrongCredentials);
    }
    let n = p.new.chars().count();
    if p.old.is_empty() || !(MIN_LEN..=MAX_LEN).contains(&n) || p.new == p.old {
        return Err(ApiError::BadRequest);
    }

    // Dentro de la misma transacción cambiamos del rol de negocio a rol_auth
    sqlx::query("SELECT set_config('role', 'rol_auth', true)")
        .execute(&mut *s.tx)
        .await?;

    let stored: Option<Option<String>> =
        sqlx::query_scalar("SELECT contrasena FROM usuario WHERE id = $1")
            .bind(id)
            .fetch_optional(&mut *s.tx)
            .await?;

    let Some(Some(current_hash)) = stored else {
        return Err(ApiError::WrongCredentials);
    };

    let (old, new) = (p.old, p.new);
    let new_hash = tokio::task::spawn_blocking(move || {
        if verify_password(&old, &current_hash) {
            hash_password(&new).map(Some)
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(|_| ApiError::CreatedToken)??;

    let Some(new_hash) = new_hash else {
        return Err(ApiError::WrongCredentials);
    };

    // modified_at lo actualiza el trigger
    let res = sqlx::query("UPDATE usuario SET contrasena = $1 WHERE id = $2")
        .bind(new_hash)
        .bind(id)
        .execute(&mut *s.tx)
        .await?;

    if res.rows_affected() == 0 {
        return Err(ApiError::NotFound);
    }

    s.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

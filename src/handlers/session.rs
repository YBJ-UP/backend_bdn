use std::sync::Arc;

use axum::{extract::FromRequestParts, http::request::Parts};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    AppState,
    model::{claims::Claims, db_role::DbRole, errors::ApiError},
};

pub struct Session {
    pub user_id: Uuid,
    pub role: DbRole,
    pub tx: Transaction<'static, Postgres>,
}

impl Session {
    pub fn require(&self, allowed: &[DbRole]) -> Result<(), ApiError> {
        if allowed.contains(&self.role) {
            Ok(())
        } else {
            Err(ApiError::WrongCredentials)
        }
    }

    pub async fn commit(self) -> Result<(), ApiError> {
        self.tx.commit().await?;
        Ok(())
    }
}

impl FromRequestParts<Arc<AppState>> for Session {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, ApiError> {
        let claims = Claims::from_request_parts(parts, state).await?;
        let mut tx = state.pg.begin().await?;

        sqlx::query("SELECT set_config('role', 'rol_auth', true)")
            .execute(&mut *tx)
            .await?;

        sqlx::query("SELECT set_config('app.user_id', $1, true)")
            .bind(claims.sub.to_string())
            .execute(&mut *tx)
            .await?;

        let (rol, tipo, estado): (String, Option<String>, String) = sqlx::query_as(
            "SELECT r.nombre, a.tipo, u.estado
             FROM usuario u
             JOIN rol r ON r.id = u.id_rol
             LEFT JOIN area a ON a.id = u.id_area
             WHERE u.id = $1",
        )
        .bind(claims.sub)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(ApiError::InvalidToken)?;

        if estado != "ACTIVO" {
            return Err(ApiError::InvalidToken);
        }
        let role = DbRole::resolve_role(&rol, tipo.as_deref()).ok_or(ApiError::WrongCredentials)?;

        tracing::info!("Iniciando petición como: {:?}", role);

        // equivalente a SET LOCAL ROLE, pero admite parámetros
        sqlx::query("SELECT set_config('role', $1, true)")
            .bind(role.as_str())
            .execute(&mut *tx)
            .await?;

        Ok(Session {
            user_id: claims.sub,
            role,
            tx,
        })
    }
}

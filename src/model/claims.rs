use axum::RequestPartsExt;
use std::fmt::Display;

use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use jsonwebtoken::{Validation, decode, errors::ErrorKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{errors::ApiError, keys::KEYS};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub exp: usize,
}

impl Display for Claims {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Sub: {}\nExpire: {}", self.sub, self.exp)
    }
}

impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    /// This function acts as a guard for protecting requests  
    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // Extract the token from the authorization header
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| ApiError::InvalidToken)?;

        if bearer.token().is_empty() {
            return Err(ApiError::MissingCredentials);
        }

        // Decode the user data
        match decode::<Claims>(bearer.token(), &KEYS.decoding, &Validation::default()) {
            Ok(value) => {
                tracing::info!("Req from {} has just arrived", value.claims.sub);
                Ok(value.claims)
            }
            Err(err) => match err.kind() {
                ErrorKind::ExpiredSignature => Err(ApiError::ExpiredToken),
                _ => Err(ApiError::InvalidToken),
            },
        }
    }
}

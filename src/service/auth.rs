use jsonwebtoken::{Header, encode};
use uuid::Uuid;

use crate::{
    dto::auth_dto::AuthDto,
    model::{claims::Claims, errors::ApiError, keys::KEYS},
    utils::time::now,
};

const JWT_TTL_MINUTES: u32 = 60 * 60;

#[derive(Default)]
pub struct AuthService {}

impl AuthService {
    pub fn new() -> Self {
        Self {}
    }

    pub fn gen_token(&self, user_id: &Uuid) -> Result<AuthDto, ApiError> {
        let claims: Claims = Claims {
            sub: user_id.to_owned(),
            exp: now() + JWT_TTL_MINUTES as usize,
        };

        let access_token = encode(&Header::default(), &claims, &KEYS.encoding)
            .map_err(|_| ApiError::CreatedToken)?;

        Ok(AuthDto::new(access_token))
    }
}

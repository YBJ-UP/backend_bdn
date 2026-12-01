use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct AuthDto {
    pub access_token: String,
    pub token_type: String,
}

impl AuthDto {
    pub fn new(access_token: String) -> Self {
        Self {
            access_token,
            token_type: "Bearer".to_string(),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct LoginReqDto {
    pub email: String,
    pub password: String,
}

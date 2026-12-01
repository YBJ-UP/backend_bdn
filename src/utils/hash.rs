use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::phc::SaltString,
};

use crate::model::errors::ApiError;

pub fn hash_password(pw: &str) -> Result<String, ApiError> {
    let sal = SaltString::generate();

    let hashed = Argon2::default()
        .hash_password_with_salt(pw.as_bytes(), sal.as_bytes())
        .map_err(|_e| ApiError::CreatedToken)?;

    Ok(hashed.to_string())
}

pub fn verify_password(pw: &str, hash: &str) -> bool {
    let parsed_hash = match PasswordHash::new(hash) {
        Ok(hash) => hash,
        Err(_) => return false,
    };

    Argon2::default()
        .verify_password(pw.as_bytes(), &parsed_hash)
        .is_ok()
}

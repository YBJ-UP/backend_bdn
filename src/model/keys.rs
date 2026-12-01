use std::{env::var, process, sync::LazyLock};

use jsonwebtoken::{DecodingKey, EncodingKey};

pub struct Keys {
    pub encoding: EncodingKey,
    pub decoding: DecodingKey,
}

impl Keys {
    fn new(secret: &[u8]) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret),
            decoding: DecodingKey::from_secret(secret),
        }
    }
}
pub static KEYS: LazyLock<Keys> = LazyLock::new(|| {
    let secret = var("JWT_SECRET").unwrap_or_else(|_| {
        tracing::error!("No se configuró el secreto de JWT");
        process::exit(1)
    });
    Keys::new(secret.as_bytes())
});

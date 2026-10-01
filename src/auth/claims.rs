use chrono::TimeDelta;
use jsonwebtoken::{EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::{AppError, AppResult}};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,   // user id
    pub exp: usize,    // unix timestamp
}

#[derive(Clone, Deserialize)]
pub struct JwtSecret(Vec<u8>);
impl std::fmt::Debug for JwtSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "JwtSecret(REDACTED)")
    }
}
impl JwtSecret {
    pub fn new(key: Vec<u8>) -> Self {
        Self(key)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}
pub struct UserId(pub Uuid);

pub fn issue_token(user_id: &UserId, secret: &JwtSecret, expire_delta: TimeDelta) -> jsonwebtoken::errors::Result<String> {
    let UserId(user_id_inner) = user_id;
    let claims = Claims {
        sub: user_id_inner.to_string(),
        exp: (chrono::Utc::now() + expire_delta).timestamp() as usize,
    };

    let JwtSecret(secret_key) = secret;
    jsonwebtoken::encode(&Header::default(), &claims, &EncodingKey::from_secret(secret_key))
}

pub fn extract_user_uuid_from_claims(claims: Claims) -> AppResult<Uuid> {
    let Claims { sub: user_id_str, exp: _ } = claims;
    Uuid::parse_str(&user_id_str)
        .map_err(|_| AppError::UserNotFoundError)
}
use std::env;

use jsonwebtoken::{EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub user_id: Uuid,
}

pub fn generate_token(username: &str, user_id: &Uuid) -> Result<String, String> {
    let expiry = OffsetDateTime::now_utc() + Duration::hours(24);

    let claims = Claims {
        sub: username.to_string(),
        exp: expiry.unix_timestamp() as usize,
        user_id: *user_id,
    };
    let secret = env::var("JWT_SECRET").map_err(|_| "JWT_SECRET must be set".to_string())?;

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| e.to_string())
}

use std::env;

use crate::utils::jwt::Claims;
use axum::{
    extract::{FromRequest, FromRequestParts},
    http::{StatusCode, header::COOKIE},
};
use jsonwebtoken::{DecodingKey, Validation, decode};

impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let cookie_header = parts
            .headers
            .get(COOKIE)
            .and_then(|v| v.to_str().ok())
            .ok_or((StatusCode::UNAUTHORIZED, "Missing cookie".into()))?;

        let token = cookie_header
            .split("; ")
            .find(|c| c.starts_with("auth_token="))
            .and_then(|c| c.strip_prefix("auth_token="))
            .ok_or((StatusCode::UNAUTHORIZED, "Token not found".into()))?;

        let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

        // 3️⃣ Verify + decode JWT
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid or expired token".into()))?;

        Ok(data.claims)
    }
}

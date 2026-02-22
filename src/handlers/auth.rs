use axum::{
    Json,
    extract::State,
    http::{StatusCode, header::SET_COOKIE},
    response::{IntoResponse, Response},
};
use bcrypt::{DEFAULT_COST, hash, verify};
use chrono::format;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::utils::{error::ApiError, jwt::{self, Claims, generate_token}};

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

pub async fn register(
    State(state): State<PgPool>,
    Json(payload): Json<AuthRequest>,
) -> Result<StatusCode, ApiError> {
    let hashed_password = hash(payload.password, DEFAULT_COST).map_err(|_| {
        ApiError::InternServerError
    })?;

    // 2. Insert into DB
    sqlx::query!(
        "INSERT INTO users (username, password_hash) VALUES ($1, $2)",
        payload.username,
        hashed_password
    )
    .execute(&state)
    .await
    .map_err(|e| {
        if let Some(db_err) = e.as_database_error() {
            if db_err.code() == Some("23505".into()) {
                return ApiError::Conflict("Username already exists".into());
            }
        }

        ApiError::InternServerError
    })?;

    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(state): State<PgPool>,
    Json(payload): Json<AuthRequest>,
) -> Result<Response, ApiError> {
    // 1️⃣ Validate input
    if payload.username.trim().is_empty() {
        return Err(ApiError::BadRequest("Username should not be empty".into()));
    }

    if payload.password.trim().is_empty() {
        return Err(ApiError::BadRequest("Password should not be empty".into()));
    }
    // need to write query to get the user from

    let user = sqlx::query!(
        "SELECT password_hash, id FROM users WHERE username = $1",
        payload.username
    )
    .fetch_optional(&state)
    .await
    .map_err(|_| ApiError::InternServerError)?;

    let user = match user {
        Some(u) => u,
        None => {
            return Err(ApiError::Unauthorized);
        }
    };

    // need to write function to compare the password

    let pass_valid = verify(&payload.password, &user.password_hash).map_err(|_| ApiError::InternServerError)?;

    if !pass_valid {
        return Err(ApiError::Unauthorized);
    };

    let token = generate_token(&payload.username, &user.id)
        .map_err(|_| ApiError::InternServerError)?;

    // ✅ Build cookie
    let cookie = format!(
        "auth_token={}; HttpOnly; Path=/; Max-Age=86400; SameSite=Lax",
        token
    );

    let mut response = StatusCode::OK.into_response();

    response.headers_mut().insert(
        SET_COOKIE,
        cookie.parse().map_err(|_| ApiError::InternServerError)?,
    );

    Ok(response)
}
pub async fn me(
    claims: Claims,
) -> Result<Json<serde_json::Value>, ApiError> {
    Ok(Json(serde_json::json!({
        "id": claims.user_id,
        "username": claims.sub
    })))
}

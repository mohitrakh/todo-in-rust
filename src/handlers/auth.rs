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

use crate::utils::jwt::{self, Claims, generate_token};

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

pub async fn register(
    State(state): State<PgPool>,
    Json(payload): Json<AuthRequest>,
) -> Result<StatusCode, (StatusCode, String)> {
    let hashed_password = hash(payload.password, DEFAULT_COST).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to hash password".into(),
        )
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
                return (StatusCode::CONFLICT, "Username already exists".into());
            }
        }

        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database error: {}", e),
        )
    })?;

    Ok(StatusCode::CREATED)
}

pub async fn login(
    State(state): State<PgPool>,
    Json(payload): Json<AuthRequest>,
) -> Result<Response, (StatusCode, String)> {
    // 1️⃣ Validate input
    if payload.username.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Username should not be empty".into(),
        ));
    }

    if payload.password.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "Password should not be empty".into(),
        ));
    }
    // need to write query to get the user from

    let user = sqlx::query!(
        "SELECT password_hash, id FROM users WHERE username = $1",
        payload.username
    )
    .fetch_optional(&state)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Database error: {}", e),
        )
    })?;

    let user = match user {
        Some(u) => u,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Invalid username or password".into(),
            ));
        }
    };

    // need to write function to compare the password

    let pass_valid = verify(&payload.password, &user.password_hash).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Something went wrong!".into(),
        )
    })?;

    if !pass_valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Invalid username or passowrd".into(),
        ));
    };

    let token = generate_token(&payload.username, &user.id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    // ✅ Build cookie
    let cookie = format!(
        "auth_token={}; HttpOnly; Path=/; Max-Age=86400; SameSite=Lax",
        token
    );

    let mut response = StatusCode::OK.into_response();

    response.headers_mut().insert(
        SET_COOKIE,
        cookie.parse().map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to set cookie".to_string(),
            )
        })?,
    );

    Ok(response)
}
pub async fn me(
    claims: Claims,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::json!({
        "id": claims.user_id,
        "username": claims.sub
    })))
}

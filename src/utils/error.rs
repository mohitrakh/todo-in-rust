use axum::{Json, http::StatusCode, response::{IntoResponse, Response}};
use serde_json::json;
use tracing::error;


pub enum ApiError {
 BadRequest(String),
 Unauthorized,
 NotFound,
 InternServerError,
 Conflict(String)   
}


impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            Self::NotFound => (StatusCode::NOT_FOUND, "Not Found".to_string()),
            Self::InternServerError => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error".to_string()),
            Self::Conflict(msg) => (StatusCode::CONFLICT, msg),
        };
        
        let body  = Json(json!({"error": message}));

        (status, body).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        error!("Database error: {:?}", err);
        Self::InternServerError
    }
}

impl From<bcrypt::BcryptError> for ApiError {
    fn from(_: bcrypt::BcryptError) -> Self {
        Self::InternServerError
    }
}

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    models::{CreateTodo, Todo},
    utils::jwt::Claims,
};

pub async fn get_todo(
    State(state): State<PgPool>,
    claims: Claims,
) -> Result<Json<Vec<Todo>>, (StatusCode, String)> {
    let todos = sqlx::query_as!(
        Todo,
        "SELECT id, user_id, title, completed FROM todos WHERE user_id = $1",
        claims.user_id
    )
    .fetch_all(&state)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(todos))
}

pub async fn create_todo(
    State(state): State<PgPool>,
    claims: Claims,
    Json(payload): Json<CreateTodo>,
) -> Result<Json<Todo>, (StatusCode, String)> {
    let todo = sqlx::query_as!(
        Todo,
        "INSERT INTO todos (user_id, title) VALUES ($1, $2) 
         RETURNING id, user_id, title, completed",
        claims.user_id,
        payload.title
    )
    .fetch_one(&state)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(todo))
}

pub async fn delete_todo(
    State(state): State<PgPool>,
    claims: Claims,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, (StatusCode, String)> {
    let result = sqlx::query!(
        "DELETE FROM todos WHERE id = $1 AND user_id = $2",
        id,
        claims.user_id
    )
    .execute(&state)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn toggle_todo(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    claims: Claims,
) -> Result<Json<Todo>, (StatusCode, String)> {
    let todo = sqlx::query_as!(
        Todo,
        "UPDATE todos SET completed = NOT completed 
         WHERE id = $1 AND user_id = $2 
         RETURNING id, user_id, title, completed",
        id,
        claims.user_id
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| {
        (
            StatusCode::NOT_FOUND,
            "Todo not found or unauthorized".into(),
        )
    })?;
    Ok(Json(todo))
}

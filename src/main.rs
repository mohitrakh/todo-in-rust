use std::net::SocketAddr;

use axum::{
    Router,
    routing::{delete, get, post},
};
use dotenvy::dotenv;

mod db;
mod handlers;
mod models;
mod utils;

use crate::handlers::{
    auth::{login, register, me},
    todo::{create_todo, delete_todo, get_todo, toggle_todo},
};

#[tokio::main]
async fn main() {
    dotenv().ok();

    let pool = db::init_db().await;

    let cors = tower_http::cors::CorsLayer::new()
        .allow_origin("http://localhost:5173".parse::<axum::http::HeaderValue>().unwrap())
        .allow_methods([axum::http::Method::GET, axum::http::Method::POST, axum::http::Method::PATCH, axum::http::Method::DELETE])
        .allow_headers([axum::http::header::CONTENT_TYPE, axum::http::header::AUTHORIZATION])
        .allow_credentials(true);

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/me", get(me))
        .route("/todo", get(get_todo).post(create_todo))
        .route("/todo/{id}", delete(delete_todo).patch(toggle_todo))
        .layer(cors)
        .with_state(pool);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));

    println!("🚀 Server started successfully at http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app).await.unwrap();
}

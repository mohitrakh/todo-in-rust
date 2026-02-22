use std::env;

use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn init_db() -> PgPool {
    let database_url =
        env::var("DATABASE_URL").expect("DATABASE_URL must be set in your .env File");

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create database connection pool")
}

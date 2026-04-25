// src/db.rs
use sqlx::{mysql::MySqlPoolOptions, MySqlPool};
use std::env;

pub async fn init_db() -> MySqlPool {
    let host = env::var("DATABASE_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let name = env::var("DATABASE_NAME").expect("DATABASE_NAME must be set");
    let user = env::var("DATABASE_USERNAME").expect("DATABASE_USERNAME must be set");
    let password = env::var("DATABASE_PASSWORD").unwrap_or_default();

    let database_url = format!("mysql://{}:{}@{}:{}/{}", user, password, host, 3307, name);

    MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to MySQL")
}
// src/routes/webhook_routes.rs
use axum::{routing::post, Router};
use sqlx::MySqlPool;

use crate::handlers::webhook_handler::webhook_handler;

pub fn webhook_routes(pool: MySqlPool) -> Router {
    Router::new()
        .route("/webhooks/helius", post(webhook_handler))
        .with_state(pool)
}
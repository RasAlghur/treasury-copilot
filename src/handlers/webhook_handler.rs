use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::{json, Value};
use sqlx::MySqlPool;

use crate::services::webhook_service::{
    insert_webhook_event,
    process_helius_webhook_payload,
};

pub async fn webhook_handler(
    State(pool): State<MySqlPool>,
    Json(payload): Json<Value>,
) -> impl IntoResponse {
    let payload_string = match serde_json::to_string(&payload) {
        Ok(v) => v,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                format!("failed to serialize webhook payload: {}", err),
            )
                .into_response();
        }
    };

    if let Err(err) = insert_webhook_event(&pool, "helius", &payload_string).await {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("db insert failed: {}", err),
        )
            .into_response();
    }

    let parsed_count = match process_helius_webhook_payload(&pool, &payload).await {
        Ok(count) => count,
        Err(err) => {
            eprintln!("helius parse failed: {}", err);
            0
        }
    };

    (StatusCode::OK, Json(json!({
        "ok": true,
        "parsed": parsed_count
    })))
        .into_response()
}
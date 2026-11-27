// Health check handler

use axum::response::Json;
use serde_json::{json, Value};

pub async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "RENIU Solar Platform API",
        "version": env!("CARGO_PKG_VERSION")
    }))
}


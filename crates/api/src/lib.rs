use axum::response::Json as JsonResponse;
use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    routing::{get, post, Router},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub brain: Arc<firstfront_brain::BusinessBrain>,
}

impl AppState {
    pub fn new(brain: Arc<firstfront_brain::BusinessBrain>) -> Self {
        Self { brain }
    }
}

#[derive(Deserialize)]
pub struct ChatRequest {
    pub message: String,
}

#[derive(Clone, Serialize)]
pub struct ChatResponse {
    pub id: String,
    pub message: String,
    pub model: String,
    pub created: i64,
}

#[derive(Deserialize)]
pub struct TenantConfig {
    pub tenant: firstfront_core::TenantInfo,
}

#[derive(Clone)]
pub struct TenantResponse {
    pub id: String,
    pub name: String,
    pub plan: String,
    pub created_at: chrono::DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct VoiceToggleRequest {
    pub action: String,
}

#[derive(Clone)]
pub struct VoiceResponse {
    pub recording: bool,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/chat", post(chat_handler))
        .with_state(state)
}

async fn health_handler() -> JsonResponse<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "timestamp": Utc::now(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

async fn chat_handler(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<ChatRequest>,
) -> JsonResponse<ChatResponse> {
    Json(ChatResponse {
        id: Uuid::new_v4().to_string(),
        message: format!("Echo: {}", req.message),
        model: "ollama".to_string(),
        created: Utc::now().timestamp(),
    })
}

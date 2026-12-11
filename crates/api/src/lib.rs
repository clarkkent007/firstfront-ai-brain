use axum::{
    extract::{Extension, Json, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json as JsonResponse, Response},
    routing::{delete, get, post, put},
    Router,
};
use chrono::Utc;
use firstfront_core::{
    prelude::*, CoreError, ProviderRegistry, Result, TenantConfig, TenantContext, TenantData,
    TenantManager,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower::ServiceBuilder;
use tower_http::{
    add_extension::AddExtensionLayer,
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub tenant_manager: Arc<TenantManager>,
    pub provider_registries: Arc<RwLock<HashMap<String, Arc<ProviderRegistry>>>>,
    pub brain: Arc<firstfront_brain::BusinessBrain>,
    pub voice_service: Arc<RwLock<HashMap<String, Arc<firstfront_voice::VoiceService>>>>,
}

use std::collections::HashMap;

impl AppState {
    pub async fn new(
        tenant_manager: Arc<TenantManager>,
        brain: Arc<firstfront_brain::BusinessBrain>,
    ) -> Self {
        Self {
            tenant_manager,
            provider_registries: Arc::new(RwLock::new(HashMap::new())),
            brain,
            voice_service: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn get_registry(&self, tenant_id: &str) -> Result<Arc<ProviderRegistry>> {
        let registries = self.provider_registries.read().await;
        if let Some(registry) = registries.get(tenant_id) {
            return Ok(registry.clone());
        }
        drop(registries);

        // Build registry for tenant
        let tenant_data = self
            .tenant_manager
            .get(tenant_id)
            .ok_or(CoreError::TenantNotFound(tenant_id.to_string()))?;

        let registry =
            Arc::new(ProviderRegistry::from_config(&tenant_data.config.providers).await?);

        let mut registries = self.provider_registries.write().await;
        registries.insert(tenant_id.to_string(), registry.clone());
        Ok(registry)
    }

    pub async fn get_voice_service(
        &self,
        tenant_id: &str,
    ) -> Result<Arc<firstfront_voice::VoiceService>> {
        let services = self.voice_service.read().await;
        if let Some(service) = services.get(tenant_id) {
            return Ok(service.clone());
        }
        drop(services);

        // Get registry to build voice service
        let registry = self.get_registry(tenant_id).await?;
        let voice_provider = registry.voice.clone();
        let brain = self.brain.clone();
        let tenant_data = self
            .tenant_manager
            .get(tenant_id)
            .ok_or(CoreError::TenantNotFound(tenant_id.to_string()))?;

        let tenant_context = TenantContext::new(
            tenant_data.config.tenant.id.clone(),
            tenant_data.config.tenant.name.clone(),
            format!("{:?}", tenant_data.config.tenant.plan).to_lowercase(),
        );

        let voice_service = Arc::new(
            firstfront_voice::VoiceService::new(voice_provider, brain, tenant_context).await?,
        );

        let mut services = self.voice_service.write().await;
        services.insert(tenant_id.to_string(), voice_service.clone());
        Ok(voice_service)
    }
}

// Request/Response types

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: Option<bool>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    pub id: String,
    pub message: String,
    pub model: String,
    pub usage: Option<Usage>,
    pub created: i64,
}

#[derive(Debug, Serialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Debug, Deserialize)]
pub struct TenantCreateRequest {
    pub config: TenantConfig,
}

#[derive(Debug, Serialize)]
pub struct TenantResponse {
    pub id: String,
    pub name: String,
    pub plan: String,
    pub created_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct VoiceToggleRequest {
    pub action: String, // "start" or "stop"
}

#[derive(Debug, Serialize)]
pub struct VoiceResponse {
    pub recording: bool,
    pub transcription: Option<TranscriptionResponse>,
}

#[derive(Debug, Serialize)]
pub struct TranscriptionResponse {
    pub text: String,
    pub language: String,
    pub duration: f32,
    pub segments: Vec<SegmentResponse>,
}

#[derive(Debug, Serialize)]
pub struct SegmentResponse {
    pub start: f32,
    pub end: f32,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct BrainFileRequest {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct CorrectionProposalRequest {
    pub file_path: String,
    pub old_content: String,
    pub new_content: String,
}

#[derive(Debug, Serialize)]
pub struct CorrectionProposalResponse {
    pub file_path: String,
    pub diff: String,
    pub proposed_at: chrono::DateTime<Utc>,
}

// Middleware

async fn tenant_middleware(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    mut request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> Result<Response, StatusCode> {
    let tenant_id = headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Verify tenant exists
    if state.tenant_manager.get(tenant_id).is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Add tenant context to request extensions
    let tenant_data = state.tenant_manager.get(tenant_id).unwrap();
    let context = tenant_data.context().clone();
    request.extensions_mut().insert(context);

    Ok(next.run(request).await)
}

async fn auth_middleware(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    mut request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> Result<Response, StatusCode> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let tenant_id = headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::BAD_REQUEST)?;

    // Get registry and validate token
    let registry = state
        .get_registry(tenant_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let tenant_data = state.tenant_manager.get(tenant_id).unwrap();
    let context = tenant_data.context().clone();

    let claims = registry
        .auth
        .validate_token(token, &context)
        .await
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    request.extensions_mut().insert(claims);
    request.extensions_mut().insert(context);

    Ok(next.run(request).await)
}

// Routes

pub fn create_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api_routes = Router::new()
        .route("/chat", post(chat_handler))
        .route("/chat/stream", post(chat_stream_handler))
        .route("/voice/toggle", post(voice_toggle_handler))
        .route("/voice/file", post(voice_file_handler))
        .route("/brain/context", get(brain_context_handler))
        .route("/brain/files", get(brain_files_handler))
        .route("/brain/files", post(brain_create_file_handler))
        .route("/brain/files/:path", get(brain_get_file_handler))
        .route("/brain/files/:path", put(brain_update_file_handler))
        .route("/brain/files/:path", delete(brain_delete_file_handler))
        .route(
            "/brain/correction/propose",
            post(brain_propose_correction_handler),
        )
        .route(
            "/brain/correction/apply",
            post(brain_apply_correction_handler),
        )
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            tenant_middleware,
        ));

    let public_routes = Router::new()
        .route("/health", get(health_handler))
        .route("/tenants", post(tenant_create_handler))
        .route("/tenants/:id", get(tenant_get_handler));

    Router::new()
        .nest("/api/v1", api_routes)
        .merge(public_routes)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(cors)
                .layer(AddExtensionLayer::new(state)),
        )
}

// Handlers

async fn health_handler() -> JsonResponse<serde_json::Value> {
    JsonResponse(serde_json::json!({
        "status": "healthy",
        "timestamp": Utc::now(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

async fn tenant_create_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TenantCreateRequest>,
) -> Result<JsonResponse<TenantResponse>, StatusCode> {
    req.config.validate().map_err(|_| StatusCode::BAD_REQUEST)?;

    let tenant_data = state
        .tenant_manager
        .register(req.config)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(TenantResponse {
        id: tenant_data.config().tenant.id.clone(),
        name: tenant_data.config().tenant.name.clone(),
        plan: format!("{:?}", tenant_data.config().tenant.plan).to_lowercase(),
        created_at: Utc::now(),
    }))
}

async fn tenant_get_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<JsonResponse<TenantResponse>, StatusCode> {
    let tenant_data = state.tenant_manager.get(&id).ok_or(StatusCode::NOT_FOUND)?;

    Ok(JsonResponse(TenantResponse {
        id: tenant_data.config().tenant.id.clone(),
        name: tenant_data.config().tenant.name.clone(),
        plan: format!("{:?}", tenant_data.config().tenant.plan).to_lowercase(),
        created_at: Utc::now(), // In production, store created_at
    }))
}

async fn chat_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Json(req): Json<ChatRequest>,
) -> Result<JsonResponse<ChatResponse>, StatusCode> {
    let registry = state
        .get_registry(&context.tenant_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let chat_request = firstfront_core::ChatRequest {
        messages: vec![firstfront_core::ChatMessage {
            role: firstfront_core::MessageRole::User,
            content: req.message,
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }],
        model: req.model,
        temperature: req.temperature,
        max_tokens: req.max_tokens,
        top_p: None,
        frequency_penalty: None,
        presence_penalty: None,
        stop: None,
        stream: req.stream.unwrap_or(false),
        tools: None,
        tool_choice: None,
        metadata: req.metadata,
    };

    let response = registry
        .llm
        .chat(chat_request, &context)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(ChatResponse {
        id: response.id,
        message: response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default(),
        model: response.model,
        usage: response.usage.map(|u| Usage {
            prompt_tokens: u.prompt_tokens,
            completion_tokens: u.completion_tokens,
            total_tokens: u.total_tokens,
        }),
        created: response.created,
    }))
}

async fn chat_stream_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Json(req): Json<ChatRequest>,
) -> Result<Response, StatusCode> {
    let registry = state
        .get_registry(&context.tenant_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let chat_request = firstfront_core::ChatRequest {
        messages: vec![firstfront_core::ChatMessage {
            role: firstfront_core::MessageRole::User,
            content: req.message,
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }],
        model: req.model,
        temperature: req.temperature,
        max_tokens: req.max_tokens,
        top_p: None,
        frequency_penalty: None,
        presence_penalty: None,
        stop: None,
        stream: true,
        tools: None,
        tool_choice: None,
        metadata: req.metadata,
    };

    let mut stream = registry
        .llm
        .stream_chat(chat_request, &context)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let (tx, rx) = tokio::sync::mpsc::channel(100);

    tokio::spawn(async move {
        while let Ok(Some(chunk)) = stream.next().await {
            let _ = tx.send(chunk).await;
        }
    });

    let stream = axum::response::sse::Sse::new(
        tokio_stream::wrappers::ReceiverStream::new(rx)
            .map(|chunk| {
                Ok::<_, axum::Error>(axum::response::sse::Event::default()
                    .json_data(serde_json::json!({
                        "id": chunk.id,
                        "model": chunk.model,
                        "delta": chunk.choices.first().map(|c| &c.delta.content),
                        "finish_reason": chunk.choices.first().and_then(|c| c.finish_reason.clone()),
                    })).unwrap())
            })
    );

    Ok(stream.into_response())
}

async fn voice_toggle_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Json(req): Json<VoiceToggleRequest>,
) -> Result<JsonResponse<VoiceResponse>, StatusCode> {
    let mut voice_service = state
        .get_voice_service(&context.tenant_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut service_guard =
        Arc::get_mut(&mut voice_service).ok_or(StatusCode::INTERNAL_SERVER_ERROR)?;

    match req.action.as_str() {
        "start" => {
            service_guard
                .capture
                .start_recording()
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
            Ok(JsonResponse(VoiceResponse {
                recording: true,
                transcription: None,
            }))
        }
        "stop" => {
            let result = service_guard
                .capture
                .stop_recording(&context)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            Ok(JsonResponse(VoiceResponse {
                recording: false,
                transcription: Some(TranscriptionResponse {
                    text: result.text,
                    language: result.language,
                    duration: result.duration,
                    segments: result
                        .segments
                        .into_iter()
                        .map(|s| SegmentResponse {
                            start: s.start,
                            end: s.end,
                            text: s.text,
                        })
                        .collect(),
                }),
            }))
        }
        _ => Err(StatusCode::BAD_REQUEST),
    }
}

async fn voice_file_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    // In production, use multipart form data
    Json(req): Json<serde_json::Value>,
) -> Result<JsonResponse<VoiceResponse>, StatusCode> {
    let voice_service = state
        .get_voice_service(&context.tenant_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let file_path = req
        .get("file_path")
        .and_then(|v| v.as_str())
        .ok_or(StatusCode::BAD_REQUEST)?;

    let result = voice_service
        .process_audio_file(file_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(VoiceResponse {
        recording: false,
        transcription: Some(TranscriptionResponse {
            text: result.text,
            language: result.language,
            duration: result.duration,
            segments: result
                .segments
                .into_iter()
                .map(|s| SegmentResponse {
                    start: s.start,
                    end: s.end,
                    text: s.text,
                })
                .collect(),
        }),
    }))
}

async fn brain_context_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
) -> Result<JsonResponse<serde_json::Value>, StatusCode> {
    let prompt = state
        .brain
        .build_context_prompt(&context)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(serde_json::json!({
        "prompt": prompt,
        "tenant_id": context.tenant_id,
    })))
}

async fn brain_files_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
) -> Result<JsonResponse<Vec<firstfront_brain::BrainFile>>, StatusCode> {
    let layers = state
        .brain
        .load_tenant_brain(&context)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut files = Vec::new();
    for layer in layers {
        files.extend(layer.files);
    }

    Ok(JsonResponse(files))
}

async fn brain_create_file_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Json(req): Json<BrainFileRequest>,
) -> Result<JsonResponse<firstfront_brain::BrainFile>, StatusCode> {
    let file_path = state.brain.brain_root.join(&req.path);

    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }

    tokio::fs::write(&file_path, &req.content)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let metadata = tokio::fs::metadata(&file_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(firstfront_brain::BrainFile {
        path: req.path,
        content: req.content,
        last_modified: metadata
            .modified()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR?)?
            .into(),
        metadata: HashMap::new(),
    }))
}

async fn brain_get_file_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Path(path): Path<String>,
) -> Result<JsonResponse<firstfront_brain::BrainFile>, StatusCode> {
    let file_path = state.brain.brain_root.join(&path);
    let content = tokio::fs::read_to_string(&file_path)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    let metadata = tokio::fs::metadata(&file_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(firstfront_brain::BrainFile {
        path,
        content,
        last_modified: metadata
            .modified()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR?)?
            .into(),
        metadata: HashMap::new(),
    }))
}

async fn brain_update_file_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Path(path): Path<String>,
    Json(req): Json<BrainFileRequest>,
) -> Result<JsonResponse<firstfront_brain::BrainFile>, StatusCode> {
    let file_path = state.brain.brain_root.join(&path);

    if !file_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    tokio::fs::write(&file_path, &req.content)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let metadata = tokio::fs::metadata(&file_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(firstfront_brain::BrainFile {
        path,
        content: req.content,
        last_modified: metadata
            .modified()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR?)?
            .into(),
        metadata: HashMap::new(),
    }))
}

async fn brain_delete_file_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Path(path): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let file_path = state.brain.brain_root.join(&path);

    if !file_path.exists() {
        return Err(StatusCode::NOT_FOUND);
    }

    tokio::fs::remove_file(&file_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn brain_propose_correction_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Json(req): Json<CorrectionProposalRequest>,
) -> Result<JsonResponse<CorrectionProposalResponse>, StatusCode> {
    let proposal = state
        .brain
        .propose_correction(&context, &req.file_path, &req.old_content, &req.new_content)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(JsonResponse(CorrectionProposalResponse {
        file_path: proposal.file_path,
        diff: proposal.diff,
        proposed_at: proposal.proposed_at,
    }))
}

async fn brain_apply_correction_handler(
    State(state): State<Arc<AppState>>,
    Extension(context): Extension<TenantContext>,
    Json(req): Json<CorrectionProposalRequest>,
) -> Result<StatusCode, StatusCode> {
    let proposal = firstfront_brain::CorrectionProposal {
        file_path: req.file_path,
        old_content: req.old_content,
        new_content: req.new_content,
        diff: String::new(),
        proposed_at: Utc::now(),
    };

    state
        .brain
        .apply_correction(proposal)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

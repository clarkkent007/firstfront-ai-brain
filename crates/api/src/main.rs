use firstfront_api::{create_router, AppState};
use firstfront_brain::BusinessBrain;
use firstfront_core::{ProviderConfig, TenantConfig, TenantManager};
use firstfront_db_postgres::PostgresProvider;
use firstfront_git_gitea::GiteaProvider;
use firstfront_llm_ollama::OllamaProvider;
use firstfront_vector_pgvector::PgVectorProvider;
use firstfront_voice_faster_whisper::FasterWhisperProvider;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting FirstFront AI Brain API server...");

    // Load tenant config
    let tenant_config = TenantConfig::from_file("config/tenant.toml")?;
    tenant_config.validate()?;

    // Initialize providers
    let db = Arc::new(
        PostgresProvider::new(&tenant_config.providers.database.as_postgres().unwrap()).await?,
    );
    let vector = Arc::new(
        PgVectorProvider::new(&tenant_config.providers.vector.as_pgvector().unwrap()).await?,
    );
    let git = Arc::new(GiteaProvider::new(&tenant_config.providers.git.as_gitea().unwrap()).await?);
    let brain = Arc::new(
        BusinessBrain::new(
            vector.clone(),
            git.clone(),
            std::path::PathBuf::from("brain-template"),
        )
        .await?,
    );

    let voice_provider = Arc::new(
        FasterWhisperProvider::new(&tenant_config.providers.voice.as_faster_whisper().unwrap())
            .await?,
    );
    let llm_provider =
        Arc::new(OllamaProvider::new(&tenant_config.providers.llm.as_ollama().unwrap()).await?);

    // Initialize tenant manager
    let tenant_manager = Arc::new(firstfront_core::TenantManager::new());
    let tenant_data = tenant_manager.register(tenant_config.clone())?;

    // Initialize app state
    let app_state = Arc::new(AppState::new(tenant_manager, brain).await);

    // Create router
    let router = create_router(app_state);

    // Start server
    let addr = "0.0.0.0:3000".parse()?;
    tracing::info!("Server listening on {}", addr);

    axum::Server::bind(&addr)
        .serve(router.into_make_service())
        .await?;

    Ok(())
}

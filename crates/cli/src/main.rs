use firstfront_core::TenantConfig;
use firstfront_db_postgres::PostgresProvider;
use firstfront_git_gitea::GiteaProvider;
use firstfront_llm_ollama::OllamaProvider;
use firstfront_vector_pgvector::PgVectorProvider;
use firstfront_voice_faster_whisper::FasterWhisperProvider;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting FirstFront AI Brain CLI...");

    let config = TenantConfig::from_file("config/tenant.toml")?;
    config.validate()?;

    let db = Arc::new(
        PostgresProvider::new(&config.providers.database.as_postgres().unwrap()).await?,
    );
    let vector = Arc::new(
        PgVectorProvider::new(&config.providers.vector.as_pgvector().unwrap()).await?,
    );
    let git = Arc::new(
        GiteaProvider::new(&config.providers.git.as_gitea().unwrap()).await?,
    );
    let brain = Arc::new(
        BusinessBrain::new(vector, git, std::path::PathBuf::from("brain-template")).await?,
    );

    let voice_provider = Arc::new(
        FasterWhisperProvider::new(&config.providers.voice.as_faster_whisper().unwrap())
            .await
            .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?,
    );

    let llm_provider = Arc::new(
        OllamaProvider::new(&config.providers.llm.as_ollama().unwrap()).await?,
    );

    tracing::info!("FirstFront AI Brain CLI initialized successfully.");

    Ok(())
}
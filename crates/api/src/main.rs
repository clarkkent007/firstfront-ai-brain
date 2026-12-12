use firstfront_api::{create_router, AppState};
use firstfront_brain::BusinessBrain;
use firstfront_core::VectorStore;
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

    tracing::info!("Starting FirstFront AI Brain API server...");

    let vector_provider = Arc::new(
        firstfront_vector_pgvector::PgVectorProvider::new(
            &firstfront_core::config::PgVectorConfig {
                connection_string: "postgres://postgres:postgres@localhost:5432/firstfront".to_string(),
                dimensions: 384,
                index_type: None,
            },
        )
        .await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?,
    ) as Arc<dyn VectorStore>;

    let git_provider = Arc::new(
        firstfront_git_gitea::GiteaProvider::new(
            &firstfront_core::config::GiteaConfig {
                base_url: "http://localhost:3000".to_string(),
                token: "".to_string(),
                username: "firstfront".to_string(),
                organization: None,
            },
        )
        .await
        .map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?,
    );

    let brain = Arc::new(
        firstfront_brain::BusinessBrain::new(
            vector_provider,
            git_provider,
            std::path::PathBuf::from("brain-template"),
        )
        .await?,
    );

    let app_state = Arc::new(AppState::new(brain));
    let router = create_router(app_state);

    let addr = "0.0.0.0:3000".parse::<std::net::SocketAddr>()?;
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router.into_make_service()).await?;

    Ok(())
}
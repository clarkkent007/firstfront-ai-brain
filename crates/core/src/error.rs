use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Provider not found: {0}")]
    ProviderNotFound(String),

    #[error("Provider initialization failed: {0}")]
    ProviderInit(String),

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Authorization error: {0}")]
    Authz(String),

    #[error("Tenant not found: {0}")]
    TenantNotFound(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Git error: {0}")]
    Git(String),

    #[error("Vector store error: {0}")]
    VectorStore(String),

    #[error("LLM error: {0}")]
    LLM(String),

    #[error("Voice processing error: {0}")]
    Voice(String),

    #[error("Email error: {0}")]
    Email(String),

    #[error("SMS error: {0}")]
    SMS(String),

    #[error("Automation error: {0}")]
    Automation(String),

    #[error("Storage error: {0}")]
    Storage(String),

    #[error("Calendar error: {0}")]
    Calendar(String),

    #[error("Billing error: {0}")]
    Billing(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("String error: {0}")]
    String(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

impl From<String> for CoreError {
    fn from(s: String) -> Self {
        CoreError::String(s)
    }
}

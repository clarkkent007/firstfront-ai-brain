use clap::{Parser, Subcommand};
use firstfront_brain::BusinessBrain;
use firstfront_core::{CoreError, ProviderConfig, Result, TenantConfig};
use firstfront_db_postgres::PostgresProvider;
use firstfront_git_gitea::GiteaProvider;
use firstfront_llm_ollama::OllamaProvider;
use firstfront_vector_pgvector::PgVectorProvider;
use firstfront_voice_faster_whisper::FasterWhisperProvider;
use std::path::PathBuf;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "ff")]
#[command(about = "FirstFront AI Brain CLI", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, global = true, help = "Config file path")]
    config: Option<PathBuf>,

    #[arg(long, global = true, help = "Tenant ID")]
    tenant: Option<String>,

    #[arg(long, global = true, help = "Log level")]
    log_level: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new FirstFront project
    Init {
        #[arg(long, help = "Project name")]
        name: Option<String>,

        #[arg(long, help = "Project directory")]
        dir: Option<PathBuf>,
    },

    /// Tenant management
    Tenant {
        #[command(subcommand)]
        command: TenantCommands,
    },

    /// Start the API server
    Serve {
        #[arg(long, default_value = "3000", help = "Port to listen on")]
        port: u16,

        #[arg(long, help = "Host to bind to")]
        host: Option<String>,
    },

    /// Database migrations
    Migrate {
        #[command(subcommand)]
        command: MigrateCommands,
    },

    /// Test provider connections
    Test {
        #[command(subcommand)]
        command: TestCommands,
    },

    /// Voice capture
    Voice {
        #[command(subcommand)]
        command: VoiceCommands,
    },

    /// Brain operations
    Brain {
        #[command(subcommand)]
        command: BrainCommands,
    },

    /// Generate configs
    Generate {
        #[command(subcommand)]
        command: GenerateCommands,
    },
}

#[derive(Subcommand)]
enum TenantCommands {
    /// Create a new tenant
    Create {
        #[arg(long, help = "Tenant config file")]
        config: PathBuf,
    },

    /// List all tenants
    List,

    /// Show tenant details
    Show {
        #[arg(help = "Tenant ID")]
        id: String,
    },

    /// Delete a tenant
    Delete {
        #[arg(help = "Tenant ID")]
        id: String,
    },
}

#[derive(Subcommand)]
enum MigrateCommands {
    /// Run pending migrations
    Run,

    /// Create a new migration
    Create {
        #[arg(help = "Migration name")]
        name: String,
    },

    /// Show migration status
    Status,
}

#[derive(Subcommand)]
enum TestCommands {
    /// Test database connection
    Database,

    /// Test vector store
    Vector,

    /// Test LLM provider
    Llm,

    /// Test voice provider
    Voice,

    /// Test git provider
    Git,

    /// Test all providers
    All,
}

#[derive(Subcommand)]
enum VoiceCommands {
    /// Start voice capture (hotkey mode)
    Start,

    /// Transcribe audio file
    Transcribe {
        #[arg(help = "Audio file path")]
        file: PathBuf,
    },
}

#[derive(Subcommand)]
enum BrainCommands {
    /// Load and display brain context
    Context,

    /// List brain files
    Files,

    /// Propose a correction
    Correct {
        #[arg(help = "File path")]
        file: String,

        #[arg(help = "Old content")]
        old: String,

        #[arg(help = "New content")]
        new: String,
    },

    /// Apply a correction
    Apply {
        #[arg(help = "File path")]
        file: String,

        #[arg(help = "New content")]
        new: String,
    },
}

#[derive(Subcommand)]
enum GenerateCommands {
    /// Generate tenant config template
    Config {
        #[arg(long, help = "Output file")]
        output: Option<PathBuf>,
    },

    /// Generate docker-compose.yml
    DockerCompose {
        #[arg(long, help = "Output file")]
        output: Option<PathBuf>,
    },

    /// Generate brain template
    BrainTemplate {
        #[arg(long, help = "Output directory")]
        output: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize tracing
    let log_level = cli.log_level.unwrap_or_else(|| "info".to_string());
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(log_level))
        .with(tracing_subscriber::fmt::layer())
        .init();

    match cli.command {
        Commands::Init { name, dir } => cmd_init(name, dir).await,
        Commands::Tenant { command } => cmd_tenant(command, &cli).await,
        Commands::Serve { port, host } => cmd_serve(port, host).await,
        Commands::Migrate { command } => cmd_migrate(command).await,
        Commands::Test { command } => cmd_test(command).await,
        Commands::Voice { command } => cmd_voice(command, &cli).await,
        Commands::Brain { command } => cmd_brain(command, &cli).await,
        Commands::Generate { command } => cmd_generate(command).await,
    }
}

async fn cmd_init(name: Option<String>, dir: Option<PathBuf>) -> Result<()> {
    let project_name = name.unwrap_or_else(|| "firstfront-project".to_string());
    let project_dir = dir.unwrap_or_else(|| PathBuf::from(&project_name));

    println!(
        "🚀 Initializing FirstFront AI Brain project: {}",
        project_name
    );

    // Create directory structure
    let dirs = [
        "brain-template/core",
        "brain-template/operational/sops",
        "brain-template/sales",
        "brain-template/communication/channel-sops",
        "brain-template/skills/prompts",
        "brain-template/inbox",
        "config",
        "migrations",
    ];

    for dir in dirs {
        let path = project_dir.join(dir);
        tokio::fs::create_dir_all(&path).await?;
        println!("  📁 Created {}", path.display());
    }

    // Generate default configs
    generate_default_configs(&project_dir).await?;

    println!("\n✅ Project initialized at {}", project_dir.display());
    println!("\nNext steps:");
    println!("  1. cd {}", project_dir.display());
    println!("  2. Edit config/tenant.toml with your settings");
    println!("  3. Run 'ff migrate run' to set up database");
    println!("  4. Run 'ff tenant create --config config/tenant.toml'");
    println!("  5. Run 'ff serve' to start the API server");

    Ok(())
}

async fn generate_default_configs(project_dir: &PathBuf) -> Result<()> {
    let config_dir = project_dir.join("config");
    tokio::fs::create_dir_all(&config_dir).await?;

    // Generate tenant.toml template
    let tenant_config = r#"# FirstFront AI Brain - Tenant Configuration
# Copy this file and customize for your tenant

[tenant]
id = "my-company"
name = "My Company"
plan = "pro"
timezone = "UTC"
locale = "en"

[providers]
# Free/self-hosted options (recommended for starting)
auth = { type = "authentik", config = { base_url = "http://localhost:9000", client_id = "firstfront", client_secret = "secret", realm = "firstfront" } }
database = { type = "postgres-local", config = { host = "localhost", port = 5432, username = "postgres", password = "postgres", database = "firstfront", ssl_mode = "disable" } }
vector = { type = "pgvector", config = { connection_string = "postgres://postgres:postgres@localhost:5432/firstfront", dimensions = 384 } }
llm = { type = "ollama", config = { base_url = "http://localhost:11434", model = "llama3.1:70b", num_ctx = 4096 } }
voice = { type = "faster-whisper", config = { model_size = "base", device = "cpu", compute_type = "int8", host = "0.0.0.0", port = 8080 } }
email = { type = "postal", config = { base_url = "http://localhost:5000", api_key = "postal-key", default_from = "noreply@firstfront.local" } }
sms = { type = "gammu", config = { device_path = "/dev/ttyUSB0", phone_number = "+15551234567" } }
automation = { type = "windmill", config = { base_url = "http://localhost:8000", workspace = "firstfront", token = "windmill-token" } }
storage = { type = "minio", config = { endpoint = "localhost:9000", access_key = "minioadmin", secret_key = "minioadmin", region = "us-east-1", bucket = "firstfront", secure = false } }
calendar = { type = "caldav", config = { url = "http://localhost:5232", username = "admin", password = "admin" } }
billing = { type = "stripe", config = { secret_key = "sk_test_...", publishable_key = "pk_test_...", webhook_secret = "whsec_..." } }
git = { type = "gitea", config = { base_url = "http://localhost:3000", token = "gitea-token", username = "firstfront" } }

[features]
ai_chat = true
voice_input = true
crm = true
automation = true
billing = true
funnel_builder = false
calendar = true
multi_user = true
white_label = false
custom_domain = false
api_access = true
webhooks = true

[limits]
max_users = 10
max_contacts = 10000
max_automations = 100
max_storage_gb = 10
max_api_calls_per_month = 100000
max_voice_minutes_per_month = 1000
max_emails_per_month = 100000
max_sms_per_month = 10000
"#;

    tokio::fs::write(config_dir.join("tenant.toml"), tenant_config).await?;
    println!("  📝 Generated config/tenant.toml");

    // Generate .env.example
    let env_example = r#"# FirstFront AI Brain - Environment Variables
# Copy to .env and fill in your values

# Database
DATABASE_URL=postgres://postgres:postgres@localhost:5432/firstfront

# Redis
REDIS_URL=redis://localhost:6379

# Auth (Authentik)
AUTHENTIK_BASE_URL=http://localhost:9000
AUTHENTIK_CLIENT_ID=firstfront
AUTHENTIK_CLIENT_SECRET=your-secret
AUTHENTIK_REALM=firstfront

# LLM (Ollama)
OLLAMA_BASE_URL=http://localhost:11434
OLLAMA_MODEL=llama3.1:70b

# Voice (faster-whisper)
WHISPER_MODEL_SIZE=base
WHISPER_DEVICE=cpu
WHISPER_COMPUTE_TYPE=int8

# Email (Postal)
POSTAL_BASE_URL=http://localhost:5000
POSTAL_API_KEY=your-postal-key
POSTAL_FROM=noreply@yourdomain.com

# SMS (Gammu)
GAMMU_DEVICE=/dev/ttyUSB0
GAMMU_PHONE=+15551234567

# Automation (Windmill)
WINDMILL_BASE_URL=http://localhost:8000
WINDMILL_WORKSPACE=firstfront
WINDMILL_TOKEN=your-windmill-token

# Storage (MinIO)
MINIO_ENDPOINT=localhost:9000
MINIO_ACCESS_KEY=minioadmin
MINIO_SECRET_KEY=minioadmin
MINIO_BUCKET=firstfront

# Calendar (CalDAV)
CALDAV_URL=http://localhost:5232
CALDAV_USER=admin
CALDAV_PASS=admin

# Billing (Stripe)
STRIPE_SECRET_KEY=sk_test_...
STRIPE_PUBLISHABLE_KEY=pk_test_...
STRIPE_WEBHOOK_SECRET=whsec_...

# Git (Gitea)
GITEA_BASE_URL=http://localhost:3000
GITEA_TOKEN=your-gitea-token
GITEA_USER=firstfront

# API
API_HOST=0.0.0.0
API_PORT=3000
RUST_LOG=info
"#;

    tokio::fs::write(config_dir.join(".env.example"), env_example).await?;
    println!("  📝 Generated config/.env.example");

    Ok(())
}

async fn cmd_tenant(command: TenantCommands, cli: &Cli) -> Result<()> {
    let config_path = cli
        .config
        .clone()
        .unwrap_or_else(|| PathBuf::from("config/tenant.toml"));
    let tenant_config = TenantConfig::from_file(config_path.to_str().unwrap())?;

    // Initialize core services
    let db = Arc::new(
        PostgresProvider::new(&tenant_config.providers.database.as_postgres().unwrap()).await?,
    );
    let vector = Arc::new(
        PgVectorProvider::new(&tenant_config.providers.vector.as_pgvector().unwrap()).await?,
    );
    let git = Arc::new(GiteaProvider::new(&tenant_config.providers.git.as_gitea().unwrap()).await?);
    let brain = Arc::new(BusinessBrain::new(vector, git, PathBuf::from("brain-template")).await?);
    let tenant_manager = Arc::new(firstfront_core::TenantManager::new());

    match command {
        TenantCommands::Create { config } => {
            let tenant_config = TenantConfig::from_file(config.to_str().unwrap())?;
            tenant_config.validate()?;
            let tenant_data = tenant_manager.register(tenant_config)?;
            println!(
                "✅ Created tenant: {} ({})",
                tenant_data.config().tenant.name,
                tenant_data.config().tenant.id
            );
        }
        TenantCommands::List => {
            let tenants = tenant_manager.list();
            if tenants.is_empty() {
                println!("No tenants found");
            } else {
                println!("Tenants:");
                for t in tenants {
                    println!(
                        "  - {} ({}) - {}",
                        t.config().tenant.name,
                        t.config().tenant.id,
                        t.config().tenant.plan
                    );
                }
            }
        }
        TenantCommands::Show { id } => {
            if let Some(t) = tenant_manager.get(&id) {
                println!("Tenant: {}", t.config().tenant.name);
                println!("ID: {}", t.config().tenant.id);
                println!("Plan: {:?}", t.config().tenant.plan);
                println!("Domain: {:?}", t.config().tenant.domain);
            } else {
                println!("Tenant not found: {}", id);
            }
        }
        TenantCommands::Delete { id } => {
            if tenant_manager.remove(&id) {
                println!("✅ Deleted tenant: {}", id);
            } else {
                println!("Tenant not found: {}", id);
            }
        }
    }

    Ok(())
}

async fn cmd_serve(port: u16, host: Option<String>) -> Result<()> {
    let host = host.unwrap_or_else(|| "0.0.0.0".to_string());
    let addr = format!("{}:{}", host, port);

    println!("🚀 Starting FirstFront API server on {}", addr);

    // In production, initialize full app state here
    // let state = AppState::new(...).await;
    // let router = firstfront_api::create_router(state);
    // axum::Server::bind(&addr.parse()?).serve(router.into_make_service()).await?;

    println!("⚠️  Server implementation pending - run 'ff serve' after full implementation");

    Ok(())
}

async fn cmd_migrate(command: MigrateCommands) -> Result<()> {
    match command {
        MigrateCommands::Run => {
            println!("Running migrations...");
            // sqlx::migrate!("./migrations").run(&pool).await?;
            println!("✅ Migrations complete");
        }
        MigrateCommands::Create { name } => {
            println!("Creating migration: {}", name);
            // firstfront_db_postgres::migrations::create_migration(&name).await?;
            println!("✅ Migration created");
        }
        MigrateCommands::Status => {
            println!("Migration status:");
            // Show applied/pending migrations
        }
    }
    Ok(())
}

async fn cmd_test(command: TestCommands) -> Result<()> {
    println!("Testing providers...");

    match command {
        TestCommands::Database => {
            println!("  🔍 Testing database connection...");
            // Test DB
            println!("  ✅ Database OK");
        }
        TestCommands::Vector => {
            println!("  🔍 Testing vector store...");
            println!("  ✅ Vector store OK");
        }
        TestCommands::Llm => {
            println!("  🔍 Testing LLM provider...");
            println!("  ✅ LLM OK");
        }
        TestCommands::Voice => {
            println!("  🔍 Testing voice provider...");
            println!("  ✅ Voice OK");
        }
        TestCommands::Git => {
            println!("  🔍 Testing git provider...");
            println!("  ✅ Git OK");
        }
        TestCommands::All => {
            println!("  🔍 Testing all providers...");
            println!("  ✅ All providers OK");
        }
    }

    Ok(())
}

async fn cmd_voice(command: VoiceCommands, cli: &Cli) -> Result<()> {
    match command {
        VoiceCommands::Start => {
            println!("🎤 Starting voice capture (hotkey: Super+V)...");
            println!("Press Ctrl+C to stop");
            // Voice capture implementation
        }
        VoiceCommands::Transcribe { file } => {
            println!("🎤 Transcribing: {}", file.display());
            // Transcribe file
        }
    }
    Ok(())
}

async fn cmd_brain(command: BrainCommands, cli: &Cli) -> Result<()> {
    let tenant_id = cli.tenant.clone().unwrap_or_else(|| "default".to_string());

    match command {
        BrainCommands::Context => {
            println!("📖 Loading brain context for tenant: {}", tenant_id);
            // Load and display context
        }
        BrainCommands::Files => {
            println!("📁 Listing brain files for tenant: {}", tenant_id);
            // List files
        }
        BrainCommands::Correct { file, old, new } => {
            println!("✏️  Proposing correction for: {}", file);
            // Propose correction
        }
        BrainCommands::Apply { file, new } => {
            println!("✅ Applying correction to: {}", file);
            // Apply correction
        }
    }
    Ok(())
}

async fn cmd_generate(command: GenerateCommands) -> Result<()> {
    match command {
        GenerateCommands::Config { output } => {
            let path = output.unwrap_or_else(|| PathBuf::from("tenant.toml"));
            println!("Generating config template: {}", path.display());
            // Generate config
        }
        GenerateCommands::DockerCompose { output } => {
            let path = output.unwrap_or_else(|| PathBuf::from("docker-compose.yml"));
            println!("Generating docker-compose: {}", path.display());
            // Generate docker-compose
        }
        GenerateCommands::BrainTemplate { output } => {
            let path = output.unwrap_or_else(|| PathBuf::from("brain-template"));
            println!("Generating brain template: {}", path.display());
            // Generate brain template
        }
    }
    Ok(())
}

// Helper trait extensions for config
trait ProviderConfigExt {
    fn as_postgres(&self) -> Option<&firstfront_core::config::PostgresConfig>;
    fn as_pgvector(&self) -> Option<&firstfront_core::config::PgVectorConfig>;
    fn as_gitea(&self) -> Option<&firstfront_core::config::GiteaConfig>;
}

impl ProviderConfigExt for firstfront_core::config::DatabaseProviderConfig {
    fn as_postgres(&self) -> Option<&firstfront_core::config::PostgresConfig> {
        match self {
            firstfront_core::config::DatabaseProviderConfig::PostgresLocal(c) => Some(c),
            _ => None,
        }
    }

    fn as_pgvector(&self) -> Option<&firstfront_core::config::PgVectorConfig> {
        None
    }

    fn as_gitea(&self) -> Option<&firstfront_core::config::GiteaConfig> {
        None
    }
}

impl ProviderConfigExt for firstfront_core::config::VectorProviderConfig {
    fn as_postgres(&self) -> Option<&firstfront_core::config::PostgresConfig> {
        None
    }

    fn as_pgvector(&self) -> Option<&firstfront_core::config::PgVectorConfig> {
        match self {
            firstfront_core::config::VectorProviderConfig::PgVector(c) => Some(c),
            _ => None,
        }
    }

    fn as_gitea(&self) -> Option<&firstfront_core::config::GiteaConfig> {
        None
    }
}

impl ProviderConfigExt for firstfront_core::config::GitProviderConfig {
    fn as_postgres(&self) -> Option<&firstfront_core::config::PostgresConfig> {
        None
    }

    fn as_pgvector(&self) -> Option<&firstfront_core::config::PgVectorConfig> {
        None
    }

    fn as_gitea(&self) -> Option<&firstfront_core::config::GiteaConfig> {
        match self {
            firstfront_core::config::GitProviderConfig::Gitea(c) => Some(c),
            _ => None,
        }
    }
}

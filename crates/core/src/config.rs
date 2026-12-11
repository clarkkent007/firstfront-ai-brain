use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantConfig {
    pub tenant: TenantInfo,
    pub providers: ProviderConfig,
    pub features: FeatureFlags,
    pub limits: ResourceLimits,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantInfo {
    pub id: String,
    pub name: String,
    pub plan: PlanTier,
    pub domain: Option<String>,
    pub logo_url: Option<String>,
    pub timezone: String,
    pub locale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PlanTier {
    Free,
    Starter,
    Pro,
    Enterprise,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub auth: AuthProviderConfig,
    pub database: DatabaseProviderConfig,
    pub vector: VectorProviderConfig,
    pub llm: LLMProviderConfig,
    pub voice: VoiceProviderConfig,
    pub email: EmailProviderConfig,
    pub sms: SMSProviderConfig,
    pub automation: AutomationProviderConfig,
    pub storage: StorageProviderConfig,
    pub calendar: CalendarProviderConfig,
    pub billing: BillingProviderConfig,
    pub git: GitProviderConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum AuthProviderConfig {
    Authentik(AuthentikConfig),
    Clerk(ClerkConfig),
    Supabase(SupabaseAuthConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthentikConfig {
    pub base_url: String,
    pub client_id: String,
    pub client_secret: String,
    pub realm: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClerkConfig {
    pub publishable_key: String,
    pub secret_key: String,
    pub api_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupabaseAuthConfig {
    pub url: String,
    pub anon_key: String,
    pub service_role_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum DatabaseProviderConfig {
    PostgresLocal(PostgresConfig),
    Neon(NeonConfig),
    Supabase(SupabaseDBConfig),
    PlanetScale(PlanetScaleConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostgresConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
    pub ssl_mode: Option<String>,
    pub max_connections: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NeonConfig {
    pub connection_string: String,
    pub project_id: String,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupabaseDBConfig {
    pub url: String,
    pub service_role_key: String,
    pub pooler_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanetScaleConfig {
    pub host: String,
    pub username: String,
    pub password: String,
    pub database: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum VectorProviderConfig {
    PgVector(PgVectorConfig),
    Pinecone(PineconeConfig),
    Weaviate(WeaviateConfig),
    Qdrant(QdrantConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PgVectorConfig {
    pub connection_string: String,
    pub dimensions: usize,
    pub index_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PineconeConfig {
    pub api_key: String,
    pub environment: String,
    pub index_name: String,
    pub namespace: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaviateConfig {
    pub url: String,
    pub api_key: Option<String>,
    pub class_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QdrantConfig {
    pub url: String,
    pub api_key: Option<String>,
    pub collection_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum LLMProviderConfig {
    Ollama(OllamaConfig),
    OpenAI(OpenAIConfig),
    Anthropic(AnthropicConfig),
    VLLM(VLLMConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaConfig {
    pub base_url: String,
    pub model: String,
    pub timeout_secs: Option<u64>,
    pub num_ctx: Option<u32>,
    pub num_gpu: Option<u32>,
    pub num_thread: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIConfig {
    pub api_key: String,
    pub base_url: Option<String>,
    pub organization: Option<String>,
    pub model: String,
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnthropicConfig {
    pub api_key: String,
    pub base_url: Option<String>,
    pub model: String,
    pub timeout_secs: Option<u64>,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VLLMConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum VoiceProviderConfig {
    FasterWhisper(FasterWhisperConfig),
    OpenAIWhisper(OpenAIWhisperConfig),
    Deepgram(DeepgramConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FasterWhisperConfig {
    pub model_size: String,
    pub device: String,
    pub compute_type: String,
    pub language: Option<String>,
    pub beam_size: Option<u32>,
    pub vad_filter: Option<bool>,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAIWhisperConfig {
    pub api_key: String,
    pub model: String,
    pub language: Option<String>,
    pub prompt: Option<String>,
    pub response_format: Option<String>,
    pub temperature: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepgramConfig {
    pub api_key: String,
    pub model: String,
    pub language: Option<String>,
    pub smart_format: Option<bool>,
    pub punctuate: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum EmailProviderConfig {
    Postal(PostalConfig),
    Resend(ResendConfig),
    SendGrid(SendGridConfig),
    SES(SESConfig),
    SMTP(SMTPConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostalConfig {
    pub base_url: String,
    pub api_key: String,
    pub default_from: String,
    pub default_from_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResendConfig {
    pub api_key: String,
    pub default_from: String,
    pub default_from_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendGridConfig {
    pub api_key: String,
    pub default_from: String,
    pub default_from_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SESConfig {
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub default_from: String,
    pub default_from_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SMTPConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub encryption: Option<String>,
    pub default_from: String,
    pub default_from_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum SMSProviderConfig {
    Gammu(GammuConfig),
    Twilio(TwilioConfig),
    Plivo(PlivoConfig),
    Telnyx(TelnyxConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GammuConfig {
    pub device_path: String,
    pub phone_number: String,
    pub smsc_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwilioConfig {
    pub account_sid: String,
    pub auth_token: String,
    pub from_number: String,
    pub messaging_service_sid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlivoConfig {
    pub auth_id: String,
    pub auth_token: String,
    pub from_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelnyxConfig {
    pub api_key: String,
    pub from_number: String,
    pub messaging_profile_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum AutomationProviderConfig {
    Windmill(WindmillConfig),
    N8N(N8NConfig),
    Temporal(TemporalConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindmillConfig {
    pub base_url: String,
    pub workspace: String,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct N8NConfig {
    pub base_url: String,
    pub api_key: String,
    pub webhook_base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalConfig {
    pub namespace: String,
    pub server_url: String,
    pub cert_path: Option<String>,
    pub key_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum StorageProviderConfig {
    MinIO(MinIOConfig),
    S3(S3Config),
    R2(R2Config),
    GCS(GCSConfig),
    Garage(GarageConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinIOConfig {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub region: String,
    pub bucket: String,
    pub secure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Config {
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub bucket: String,
    pub endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct R2Config {
    pub account_id: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub bucket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GCSConfig {
    pub project_id: String,
    pub credentials_json: String,
    pub bucket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GarageConfig {
    pub endpoint: String,
    pub access_key: String,
    pub secret_key: String,
    pub bucket: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum CalendarProviderConfig {
    CalDAV(CalDAVConfig),
    CalCom(CalComConfig),
    Nylas(NylasConfig),
    Google(GoogleCalendarConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalDAVConfig {
    pub url: String,
    pub username: String,
    pub password: String,
    pub calendar_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalComConfig {
    pub api_key: String,
    pub base_url: Option<String>,
    pub default_calendar_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NylasConfig {
    pub api_key: String,
    pub grant_id: String,
    pub default_calendar_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleCalendarConfig {
    pub client_id: String,
    pub client_secret: String,
    pub refresh_token: String,
    pub default_calendar_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum BillingProviderConfig {
    Stripe(StripeConfig),
    KillBill(KillBillConfig),
    Lago(LagoConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripeConfig {
    pub secret_key: String,
    pub publishable_key: String,
    pub webhook_secret: String,
    pub api_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KillBillConfig {
    pub url: String,
    pub username: String,
    pub password: String,
    pub api_key: String,
    pub tenant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LagoConfig {
    pub api_key: String,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "config")]
pub enum GitProviderConfig {
    Gitea(GiteaConfig),
    GitHub(GitHubConfig),
    GitLab(GitLabConfig),
    Forgejo(ForgejoConfig),
    Custom(CustomProviderConfig),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiteaConfig {
    pub base_url: String,
    pub token: String,
    pub username: String,
    pub organization: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubConfig {
    pub token: String,
    pub owner: String,
    pub repo: String,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabConfig {
    pub base_url: String,
    pub token: String,
    pub project_id: String,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgejoConfig {
    pub base_url: String,
    pub token: String,
    pub username: String,
    pub organization: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomProviderConfig {
    pub name: String,
    pub config: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FeatureFlags {
    pub ai_chat: bool,
    pub voice_input: bool,
    pub crm: bool,
    pub automation: bool,
    pub billing: bool,
    pub funnel_builder: bool,
    pub calendar: bool,
    pub multi_user: bool,
    pub white_label: bool,
    pub custom_domain: bool,
    pub api_access: bool,
    pub webhooks: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceLimits {
    pub max_users: Option<u32>,
    pub max_contacts: Option<u32>,
    pub max_automations: Option<u32>,
    pub max_storage_gb: Option<u32>,
    pub max_api_calls_per_month: Option<u64>,
    pub max_voice_minutes_per_month: Option<u32>,
    pub max_emails_per_month: Option<u64>,
    pub max_sms_per_month: Option<u64>,
}

impl Default for ResourceLimits {
    fn default() -> Self {
        Self {
            max_users: Some(5),
            max_contacts: Some(1000),
            max_automations: Some(10),
            max_storage_gb: Some(1),
            max_api_calls_per_month: Some(10000),
            max_voice_minutes_per_month: Some(60),
            max_emails_per_month: Some(5000),
            max_sms_per_month: Some(100),
        }
    }
}

impl TenantConfig {
    pub fn from_file(path: &str) -> Result<Self, config::ConfigError> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name(path))
            .add_source(config::Environment::with_prefix("FF").separator("__"))
            .build()?;
        settings.try_deserialize()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.tenant.id.is_empty() {
            return Err("Tenant ID is required".to_string());
        }
        if self.tenant.name.is_empty() {
            return Err("Tenant name is required".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRegistryConfig {
    pub default_providers: ProviderConfig,
    pub provider_overrides: HashMap<String, ProviderConfig>,
}

use crate::error::CoreError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

pub type ProviderResult<T> = Result<T, CoreError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantContext {
    pub tenant_id: String,
    pub tenant_name: String,
    pub plan: String,
    pub features: HashMap<String, bool>,
    pub limits: HashMap<String, serde_json::Value>,
    pub metadata: HashMap<String, serde_json::Value>,
}

impl TenantContext {
    pub fn new(tenant_id: String, tenant_name: String, plan: String) -> Self {
        Self {
            tenant_id,
            tenant_name,
            plan,
            features: HashMap::new(),
            limits: HashMap::new(),
            metadata: HashMap::new(),
        }
    }

    pub fn with_features(mut self, features: HashMap<String, bool>) -> Self {
        self.features = features;
        self
    }

    pub fn with_limits(mut self, limits: HashMap<String, serde_json::Value>) -> Self {
        self.limits = limits;
        self
    }
}

#[async_trait]
pub trait AuthProvider: Send + Sync {
    async fn validate_token(
        &self,
        token: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<AuthClaims>;
    async fn refresh_token(
        &self,
        refresh_token: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<TokenPair>;
    async fn revoke_token(&self, token: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn get_user(&self, user_id: &str, tenant: &TenantContext) -> ProviderResult<UserInfo>;
    async fn create_user(
        &self,
        email: &str,
        password: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<UserInfo>;
    async fn update_user(
        &self,
        user_id: &str,
        updates: UserUpdates,
        tenant: &TenantContext,
    ) -> ProviderResult<UserInfo>;
    async fn delete_user(&self, user_id: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn list_users(
        &self,
        tenant: &TenantContext,
        limit: u32,
        offset: u32,
    ) -> ProviderResult<Vec<UserInfo>>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthClaims {
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub tenant_id: String,
    pub exp: i64,
    pub iat: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub token_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    pub roles: Vec<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub last_login: Option<chrono::DateTime<chrono::Utc>>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserUpdates {
    pub email: Option<String>,
    pub name: Option<String>,
    pub password: Option<String>,
    pub roles: Option<Vec<String>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    pub is_active: Option<bool>,
}

#[async_trait]
pub trait Database: Send + Sync {
    async fn connect(&self) -> ProviderResult<()>;
    async fn disconnect(&self) -> ProviderResult<()>;
    async fn health_check(&self) -> ProviderResult<bool>;
    async fn execute(&self, query: &str) -> ProviderResult<u64>;
    async fn fetch_one<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &self,
        query: &str,
    ) -> ProviderResult<Option<T>>;
    async fn fetch_all<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &self,
        query: &str,
    ) -> ProviderResult<Vec<T>>;
    async fn begin_transaction(&self) -> ProviderResult<Box<dyn Transaction>>;
    fn provider_name(&self) -> &'static str;
}

#[async_trait]
pub trait Transaction: Send + Sync {
    async fn execute(&mut self, query: &str) -> ProviderResult<u64>;
    async fn fetch_one<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &mut self,
        query: &str,
    ) -> ProviderResult<Option<T>>;
    async fn fetch_all<T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin>(
        &mut self,
        query: &str,
    ) -> ProviderResult<Vec<T>>;
    async fn commit(self: Box<Self>) -> ProviderResult<()>;
    async fn rollback(self: Box<Self>) -> ProviderResult<()>;
}

#[async_trait]
pub trait VectorStore: Send + Sync {
    async fn upsert(
        &self,
        vectors: Vec<VectorRecord>,
        tenant: &TenantContext,
    ) -> ProviderResult<()>;
    async fn search(
        &self,
        query_vector: Vec<f32>,
        top_k: usize,
        filter: Option<MetadataFilter>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<SearchResult>>;
    async fn delete(&self, ids: Vec<String>, tenant: &TenantContext) -> ProviderResult<()>;
    async fn get(&self, id: &str, tenant: &TenantContext) -> ProviderResult<Option<VectorRecord>>;
    async fn count(&self, tenant: &TenantContext) -> ProviderResult<u64>;
    fn provider_name(&self) -> &'static str;
    fn dimensions(&self) -> usize;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorRecord {
    pub id: String,
    pub vector: Vec<f32>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub document: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub score: f32,
    pub metadata: HashMap<String, serde_json::Value>,
    pub document: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetadataFilter {
    pub must: Vec<FilterCondition>,
    pub must_not: Vec<FilterCondition>,
    pub should: Vec<FilterCondition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterCondition {
    pub key: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equals,
    NotEquals,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    In,
    NotIn,
    Contains,
    NotContains,
    Exists,
    NotExists,
}

#[async_trait]
pub trait LLMProvider: Send + Sync {
    async fn chat(
        &self,
        request: ChatRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<ChatResponse>;
    async fn stream_chat(
        &self,
        request: ChatRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Box<dyn StreamChatResponse>>;
    async fn embed(
        &self,
        texts: Vec<String>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<Vec<f32>>>;
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>>;
    fn provider_name(&self) -> &'static str;
    fn max_context_tokens(&self) -> usize;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub top_p: Option<f32>,
    pub frequency_penalty: Option<f32>,
    pub presence_penalty: Option<f32>,
    pub stop: Option<Vec<String>>,
    pub stream: bool,
    pub tools: Option<Vec<Tool>>,
    pub tool_choice: Option<ToolChoice>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
    pub name: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub tool_type: String,
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub tool_type: String,
    pub function: FunctionDefinition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolChoice {
    None,
    Auto,
    Required,
    Function { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<ChatChoice>,
    pub usage: Option<Usage>,
    pub created: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: u32,
    pub message: ChatMessage,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[async_trait]
pub trait StreamChatResponse: Send + Sync {
    async fn next(&mut self) -> ProviderResult<Option<ChatResponseChunk>>;
    fn is_done(&self) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponseChunk {
    pub id: String,
    pub model: String,
    pub choices: Vec<ChatChoiceChunk>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatChoiceChunk {
    pub index: u32,
    pub delta: ChatMessageDelta,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessageDelta {
    pub role: Option<MessageRole>,
    pub content: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub owned_by: String,
    pub context_window: usize,
    pub capabilities: Vec<String>,
}

#[async_trait]
pub trait VoiceProvider: Send + Sync {
    async fn transcribe(
        &self,
        audio: &[u8],
        format: AudioFormat,
        tenant: &TenantContext,
    ) -> ProviderResult<TranscriptionResult>;
    async fn transcribe_stream(
        &self,
        audio_stream: Box<dyn AsyncRead + Send + Unpin>,
        format: AudioFormat,
        tenant: &TenantContext,
    ) -> ProviderResult<Box<dyn StreamTranscription>>;
    async fn synthesize(
        &self,
        text: &str,
        voice: Option<&str>,
        tenant: &TenantContext,
    ) -> ProviderResult<AudioData>;
    fn supported_formats(&self) -> Vec<AudioFormat>;
    fn supported_languages(&self) -> Vec<String>;
    fn provider_name(&self) -> &'static str;
}

use futures::AsyncRead;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioFormat {
    Wav,
    Mp3,
    Flac,
    Ogg,
    Webm,
    Raw { sample_rate: u32, channels: u16 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub text: String,
    pub language: String,
    pub duration: f32,
    pub segments: Vec<TranscriptionSegment>,
    pub confidence: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionSegment {
    pub start: f32,
    pub end: f32,
    pub text: String,
    pub confidence: Option<f32>,
}

#[async_trait]
pub trait StreamTranscription: Send + Sync {
    async fn next(&mut self) -> ProviderResult<Option<TranscriptionSegment>>;
    fn is_done(&self) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioData {
    pub data: Vec<u8>,
    pub format: AudioFormat,
    pub sample_rate: u32,
    pub channels: u16,
    pub duration: f32,
}

#[async_trait]
pub trait EmailProvider: Send + Sync {
    async fn send(
        &self,
        email: EmailMessage,
        tenant: &TenantContext,
    ) -> ProviderResult<EmailResult>;
    async fn send_batch(
        &self,
        emails: Vec<EmailMessage>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<EmailResult>>;
    async fn get_templates(&self, tenant: &TenantContext) -> ProviderResult<Vec<EmailTemplate>>;
    async fn create_template(
        &self,
        template: EmailTemplate,
        tenant: &TenantContext,
    ) -> ProviderResult<EmailTemplate>;
    async fn track_event(&self, event: EmailEvent, tenant: &TenantContext) -> ProviderResult<()>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailMessage {
    pub to: Vec<EmailAddress>,
    pub cc: Option<Vec<EmailAddress>>,
    pub bcc: Option<Vec<EmailAddress>>,
    pub from: Option<EmailAddress>,
    pub reply_to: Option<EmailAddress>,
    pub subject: String,
    pub text_body: Option<String>,
    pub html_body: Option<String>,
    pub template_id: Option<String>,
    pub template_data: Option<HashMap<String, serde_json::Value>>,
    pub attachments: Option<Vec<EmailAttachment>>,
    pub headers: Option<HashMap<String, String>>,
    pub tags: Option<Vec<String>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailAddress {
    pub email: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailAttachment {
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
    pub disposition: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailResult {
    pub id: String,
    pub status: EmailStatus,
    pub message_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailStatus {
    Queued,
    Sent,
    Delivered,
    Bounced,
    Failed,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailTemplate {
    pub id: String,
    pub name: String,
    pub subject: String,
    pub text_body: Option<String>,
    pub html_body: Option<String>,
    pub variables: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailEvent {
    pub message_id: String,
    pub event_type: EmailEventType,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub data: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmailEventType {
    Sent,
    Delivered,
    Opened,
    Clicked,
    Bounced,
    Complained,
    Unsubscribed,
    Failed,
}

#[async_trait]
pub trait SMSProvider: Send + Sync {
    async fn send(&self, message: SMSMessage, tenant: &TenantContext) -> ProviderResult<SMSResult>;
    async fn send_batch(
        &self,
        messages: Vec<SMSMessage>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<SMSResult>>;
    async fn get_status(
        &self,
        message_id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<SMSStatus>;
    async fn receive(&self, tenant: &TenantContext) -> ProviderResult<Vec<IncomingSMS>>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SMSMessage {
    pub to: String,
    pub from: Option<String>,
    pub body: String,
    pub media_urls: Option<Vec<String>>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SMSResult {
    pub id: String,
    pub status: SMSStatus,
    pub error: Option<String>,
    pub segments: u32,
    pub cost: Option<f64>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SMSStatus {
    Queued,
    Sent,
    Delivered,
    Failed,
    Undelivered,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SMSStatus {
    pub message_id: String,
    pub status: SMSStatus,
    pub delivered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingSMS {
    pub id: String,
    pub from: String,
    pub to: String,
    pub body: String,
    pub media_urls: Option<Vec<String>>,
    pub received_at: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait AutomationProvider: Send + Sync {
    async fn create_workflow(
        &self,
        workflow: WorkflowDefinition,
        tenant: &TenantContext,
    ) -> ProviderResult<Workflow>;
    async fn get_workflow(
        &self,
        id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<Workflow>>;
    async fn update_workflow(
        &self,
        id: &str,
        workflow: WorkflowDefinition,
        tenant: &TenantContext,
    ) -> ProviderResult<Workflow>;
    async fn delete_workflow(&self, id: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn list_workflows(&self, tenant: &TenantContext) -> ProviderResult<Vec<Workflow>>;
    async fn execute_workflow(
        &self,
        id: &str,
        input: serde_json::Value,
        tenant: &TenantContext,
    ) -> ProviderResult<WorkflowExecution>;
    async fn get_execution(
        &self,
        execution_id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<WorkflowExecution>>;
    async fn list_executions(
        &self,
        workflow_id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<WorkflowExecution>>;
    async fn cancel_execution(
        &self,
        execution_id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<()>;
    async fn register_webhook(
        &self,
        workflow_id: &str,
        webhook: WebhookConfig,
        tenant: &TenantContext,
    ) -> ProviderResult<Webhook>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub name: String,
    pub description: Option<String>,
    pub triggers: Vec<WorkflowTrigger>,
    pub steps: Vec<WorkflowStep>,
    pub variables: HashMap<String, serde_json::Value>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowTrigger {
    pub trigger_type: String,
    pub config: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: String,
    pub name: String,
    pub step_type: String,
    pub config: HashMap<String, serde_json::Value>,
    pub depends_on: Vec<String>,
    pub retry_policy: Option<RetryPolicy>,
    pub timeout_seconds: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    pub max_attempts: u32,
    pub initial_interval_seconds: u32,
    pub max_interval_seconds: u32,
    pub multiplier: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub definition: WorkflowDefinition,
    pub status: WorkflowStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowStatus {
    Draft,
    Active,
    Paused,
    Archived,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowExecution {
    pub id: String,
    pub workflow_id: String,
    pub status: ExecutionStatus,
    pub input: serde_json::Value,
    pub output: Option<serde_json::Value>,
    pub error: Option<String>,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub steps: Vec<StepExecution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
    TimedOut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepExecution {
    pub step_id: String,
    pub status: ExecutionStatus,
    pub input: Option<serde_json::Value>,
    pub output: Option<serde_json::Value>,
    pub error: Option<String>,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub attempts: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookConfig {
    pub url: String,
    pub events: Vec<String>,
    pub secret: Option<String>,
    pub headers: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Webhook {
    pub id: String,
    pub workflow_id: String,
    pub config: WebhookConfig,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait StorageProvider: Send + Sync {
    async fn upload(
        &self,
        key: &str,
        data: &[u8],
        content_type: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<StorageObject>;
    async fn download(&self, key: &str, tenant: &TenantContext) -> ProviderResult<Vec<u8>>;
    async fn delete(&self, key: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn list(
        &self,
        prefix: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<StorageObject>>;
    async fn exists(&self, key: &str, tenant: &TenantContext) -> ProviderResult<bool>;
    async fn get_presigned_url(
        &self,
        key: &str,
        expiration_seconds: u64,
        tenant: &TenantContext,
    ) -> ProviderResult<String>;
    async fn copy(
        &self,
        from_key: &str,
        to_key: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<StorageObject>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageObject {
    pub key: String,
    pub size: u64,
    pub content_type: String,
    pub etag: String,
    pub last_modified: chrono::DateTime<chrono::Utc>,
    pub metadata: HashMap<String, String>,
}

#[async_trait]
pub trait CalendarProvider: Send + Sync {
    async fn create_event(
        &self,
        event: CalendarEvent,
        tenant: &TenantContext,
    ) -> ProviderResult<CalendarEvent>;
    async fn get_event(
        &self,
        id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<CalendarEvent>>;
    async fn update_event(
        &self,
        id: &str,
        event: CalendarEvent,
        tenant: &TenantContext,
    ) -> ProviderResult<CalendarEvent>;
    async fn delete_event(&self, id: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn list_events(
        &self,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<CalendarEvent>>;
    async fn get_availability(
        &self,
        calendar_id: &str,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<AvailabilitySlot>>;
    async fn create_booking(
        &self,
        booking: BookingRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Booking>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: Option<String>,
    pub calendar_id: String,
    pub summary: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
    pub all_day: bool,
    pub attendees: Vec<Attendee>,
    pub recurrence: Option<RecurrenceRule>,
    pub reminders: Vec<Reminder>,
    pub status: EventStatus,
    pub transparency: EventTransparency,
    pub color_id: Option<String>,
    pub extended_properties: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attendee {
    pub email: String,
    pub name: Option<String>,
    pub status: AttendeeStatus,
    pub optional: bool,
    pub response_status: Option<AttendeeResponseStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttendeeStatus {
    NeedsAction,
    Accepted,
    Declined,
    Tentative,
    Delegated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttendeeResponseStatus {
    Accepted,
    Declined,
    Tentative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurrenceRule {
    pub frequency: RecurrenceFrequency,
    pub interval: u32,
    pub count: Option<u32>,
    pub until: Option<chrono::DateTime<chrono::Utc>>,
    pub by_day: Vec<String>,
    pub by_month_day: Vec<i32>,
    pub by_month: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurrenceFrequency {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reminder {
    pub method: ReminderMethod,
    pub minutes_before: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReminderMethod {
    Email,
    Popup,
    SMS,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    Confirmed,
    Tentative,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventTransparency {
    Opaque,
    Transparent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvailabilitySlot {
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
    pub calendar_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookingRequest {
    pub calendar_id: String,
    pub summary: String,
    pub description: Option<String>,
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
    pub attendees: Vec<Attendee>,
    pub reminders: Vec<Reminder>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Booking {
    pub id: String,
    pub event: CalendarEvent,
    pub booking_link: Option<String>,
    pub status: BookingStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BookingStatus {
    Confirmed,
    Pending,
    Cancelled,
}

#[async_trait]
pub trait BillingProvider: Send + Sync {
    async fn create_customer(
        &self,
        customer: Customer,
        tenant: &TenantContext,
    ) -> ProviderResult<Customer>;
    async fn get_customer(
        &self,
        id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<Customer>>;
    async fn update_customer(
        &self,
        id: &str,
        customer: CustomerUpdate,
        tenant: &TenantContext,
    ) -> ProviderResult<Customer>;
    async fn delete_customer(&self, id: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn create_subscription(
        &self,
        subscription: SubscriptionRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Subscription>;
    async fn get_subscription(
        &self,
        id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<Subscription>>;
    async fn update_subscription(
        &self,
        id: &str,
        subscription: SubscriptionUpdate,
        tenant: &TenantContext,
    ) -> ProviderResult<Subscription>;
    async fn cancel_subscription(&self, id: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn create_invoice(
        &self,
        invoice: InvoiceRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Invoice>;
    async fn get_invoice(
        &self,
        id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<Invoice>>;
    async fn send_invoice(&self, id: &str, tenant: &TenantContext) -> ProviderResult<()>;
    async fn create_payment_method(
        &self,
        payment_method: PaymentMethodRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<PaymentMethod>;
    async fn attach_payment_method(
        &self,
        customer_id: &str,
        payment_method_id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<()>;
    async fn handle_webhook(
        &self,
        payload: &[u8],
        signature: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<WebhookEvent>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer {
    pub id: Option<String>,
    pub email: String,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<Address>,
    pub tax_id: Option<String>,
    pub currency: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub balance: Option<i64>,
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerUpdate {
    pub email: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub address: Option<Address>,
    pub tax_id: Option<String>,
    pub currency: Option<String>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Address {
    pub line1: String,
    pub line2: Option<String>,
    pub city: String,
    pub state: Option<String>,
    pub postal_code: String,
    pub country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionRequest {
    pub customer_id: String,
    pub price_id: String,
    pub quantity: Option<u32>,
    pub trial_days: Option<u32>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    pub payment_method_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    pub customer_id: String,
    pub status: SubscriptionStatus,
    pub current_period_start: chrono::DateTime<chrono::Utc>,
    pub current_period_end: chrono::DateTime<chrono::Utc>,
    pub cancel_at_period_end: bool,
    pub canceled_at: Option<chrono::DateTime<chrono::Utc>>,
    pub trial_start: Option<chrono::DateTime<chrono::Utc>>,
    pub trial_end: Option<chrono::DateTime<chrono::Utc>>,
    pub items: Vec<SubscriptionItem>,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Active,
    PastDue,
    Canceled,
    Incomplete,
    IncompleteExpired,
    Trialing,
    Unpaid,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionItem {
    pub id: String,
    pub price_id: String,
    pub quantity: u32,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionUpdate {
    pub price_id: Option<String>,
    pub quantity: Option<u32>,
    pub trial_end: Option<chrono::DateTime<chrono::Utc>>,
    pub cancel_at_period_end: Option<bool>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceRequest {
    pub customer_id: String,
    pub items: Vec<InvoiceItem>,
    pub description: Option<String>,
    pub due_date: Option<chrono::DateTime<chrono::Utc>>,
    pub auto_advance: Option<bool>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: String,
    pub customer_id: String,
    pub status: InvoiceStatus,
    pub amount_due: i64,
    pub amount_paid: i64,
    pub amount_remaining: i64,
    pub currency: String,
    pub items: Vec<InvoiceItem>,
    pub subtotal: i64,
    pub tax: Option<i64>,
    pub total: i64,
    pub due_date: Option<chrono::DateTime<chrono::Utc>>,
    pub paid_at: Option<chrono::DateTime<chrono::Utc>>,
    pub hosted_invoice_url: Option<String>,
    pub invoice_pdf_url: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Draft,
    Open,
    Paid,
    Void,
    Uncollectible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceItem {
    pub id: Option<String>,
    pub description: String,
    pub quantity: u32,
    pub unit_amount: i64,
    pub currency: String,
    pub price_id: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentMethodRequest {
    pub customer_id: String,
    pub payment_type: PaymentType,
    pub card: Option<CardDetails>,
    pub bank_account: Option<BankAccountDetails>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentType {
    Card,
    BankTransfer,
    US_BankAccount,
    SEPA_Debit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardDetails {
    pub token: String,
    pub brand: Option<String>,
    pub last4: Option<String>,
    pub exp_month: Option<u32>,
    pub exp_year: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankAccountDetails {
    pub account_holder_name: String,
    pub account_holder_type: String,
    pub bank_name: String,
    pub routing_number: String,
    pub account_number_last4: String,
    pub country: String,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentMethod {
    pub id: String,
    pub customer_id: String,
    pub payment_type: PaymentType,
    pub card: Option<CardDetails>,
    pub bank_account: Option<BankAccountDetails>,
    pub is_default: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookEvent {
    pub id: String,
    pub event_type: String,
    pub data: serde_json::Value,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[async_trait]
pub trait GitProvider: Send + Sync {
    async fn init_repo(&self, repo_name: &str, tenant: &TenantContext) -> ProviderResult<GitRepo>;
    async fn clone_repo(
        &self,
        repo_url: &str,
        local_path: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<GitRepo>;
    async fn commit_and_push(
        &self,
        repo: &GitRepo,
        message: &str,
        files: Vec<GitFile>,
        tenant: &TenantContext,
    ) -> ProviderResult<GitCommit>;
    async fn pull(&self, repo: &GitRepo, tenant: &TenantContext) -> ProviderResult<()>;
    async fn get_file(
        &self,
        repo: &GitRepo,
        path: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<GitFile>>;
    async fn list_files(
        &self,
        repo: &GitRepo,
        path: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Vec<GitFile>>;
    async fn create_branch(
        &self,
        repo: &GitRepo,
        branch_name: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<()>;
    async fn merge_branch(
        &self,
        repo: &GitRepo,
        from_branch: &str,
        to_branch: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<GitMergeResult>;
    fn provider_name(&self) -> &'static str;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitRepo {
    pub id: String,
    pub name: String,
    pub url: String,
    pub clone_url: String,
    pub ssh_url: Option<String>,
    pub default_branch: String,
    pub is_private: bool,
    pub owner: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitFile {
    pub path: String,
    pub content: Vec<u8>,
    pub mode: Option<String>,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitCommit {
    pub sha: String,
    pub message: String,
    pub author: GitAuthor,
    pub committer: GitAuthor,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitAuthor {
    pub name: String,
    pub email: String,
    pub date: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitMergeResult {
    pub merged: bool,
    pub commit_sha: Option<String>,
    pub conflicts: Vec<String>,
}

pub mod prelude {
    pub use super::{
        Address, Attendee, AttendeeResponseStatus, AttendeeStatus, AudioData, AudioFormat,
        AuthClaims, AuthProvider, AutomationProvider, AvailabilitySlot, BankAccountDetails,
        BillingProvider, Booking, BookingRequest, BookingStatus, CalendarEvent, CalendarProvider,
        CardDetails, ChatChoice, ChatChoiceChunk, ChatMessage, ChatMessageDelta, ChatRequest,
        ChatResponse, ChatResponseChunk, CoreError, Customer, CustomerUpdate, Database,
        EmailAddress, EmailAttachment, EmailEvent, EmailEventType, EmailMessage, EmailProvider,
        EmailResult, EmailStatus, EmailTemplate, EventStatus, EventTransparency, ExecutionStatus,
        FilterCondition, FilterOperator, FunctionCall, FunctionDefinition, GitAuthor, GitCommit,
        GitFile, GitMergeResult, GitProvider, GitRepo, IncomingSMS, Invoice, InvoiceItem,
        InvoiceRequest, InvoiceStatus, LLMProvider, MessageRole, MetadataFilter, ModelInfo,
        PaymentMethod, PaymentMethodRequest, PaymentType, ProviderResult, RecurrenceFrequency,
        RecurrenceRule, Reminder, ReminderMethod, RetryPolicy, SMSMessage, SMSProvider, SMSResult,
        SMSStatus, SearchResult, StepExecution, StorageObject, StorageProvider, StreamChatResponse,
        StreamTranscription, Subscription, SubscriptionItem, SubscriptionRequest,
        SubscriptionStatus, SubscriptionUpdate, TenantContext, TokenPair, Tool, ToolCall,
        ToolChoice, Transaction, TranscriptionResult, TranscriptionSegment, Usage, UserInfo,
        UserUpdates, VectorRecord, VectorStore, VoiceProvider, Webhook, WebhookConfig,
        WebhookEvent, Workflow, WorkflowDefinition, WorkflowExecution, WorkflowStatus,
        WorkflowStep, WorkflowTrigger,
    };
}

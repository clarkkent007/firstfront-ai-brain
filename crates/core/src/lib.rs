pub mod config;
pub mod error;
pub mod registry;
pub mod tenant;
pub mod traits;

// Re-export commonly used crates for provider convenience
pub use base64;
pub use chrono;
pub use uuid;

pub use config::{
    AuthProviderConfig, FeatureFlags, PlanTier, ProviderConfig, ResourceLimits, TenantConfig,
    TenantInfo,
};
pub use error::{CoreError, Result};
pub use registry::ProviderRegistry;
pub use tenant::{TenantData, TenantManager};
pub use traits::{
    Address, Attendee, AttendeeResponseStatus, AttendeeStatus, AudioData, AudioFormat, AuthClaims,
    AuthProvider, AutomationProvider, AvailabilitySlot, BankAccountDetails, BillingProvider,
    Booking, BookingRequest, BookingStatus, CalendarEvent, CalendarProvider, CardDetails,
    ChatChoice, ChatChoiceChunk, ChatMessage, ChatMessageDelta, ChatRequest, ChatResponse,
    ChatResponseChunk, Customer, CustomerUpdate, Database, EmailAddress, EmailAttachment,
    EmailEvent, EmailEventType, EmailMessage, EmailProvider, EmailResult, EmailStatus,
    EmailTemplate, EventStatus, EventTransparency, ExecutionStatus, FilterCondition,
    FilterOperator, FunctionCall, FunctionDefinition, GitAuthor, GitCommit, GitFile,
    GitMergeResult, GitProvider, GitRepo, IncomingSMS, Invoice, InvoiceItem, InvoiceRequest,
    InvoiceStatus, LLMProvider, MessageRole, MetadataFilter, ModelInfo, PaymentMethod,
    PaymentMethodRequest, PaymentType, ProviderResult, RecurrenceFrequency, RecurrenceRule,
    Reminder, ReminderMethod, RetryPolicy, SMSMessage, SMSProvider, SMSResult, SMSStatus,
    SMSStatusResponse, SearchResult, StepExecution, StorageObject, StorageProvider,
    StreamChatResponse, StreamTranscription, Subscription, SubscriptionItem, SubscriptionRequest,
    SubscriptionStatus, SubscriptionUpdate, TenantContext, TokenPair, Tool, ToolCall, ToolChoice,
    TranscriptionResult, TranscriptionSegment, Usage, UserInfo, UserUpdates, VectorRecord,
    VectorStore, VoiceProvider, Webhook, WebhookConfig, WebhookEvent, Workflow, WorkflowDefinition,
    WorkflowExecution, WorkflowStatus, WorkflowStep, WorkflowTrigger,
};

pub mod prelude {
    pub use crate::{
        Address, Attendee, AttendeeResponseStatus, AttendeeStatus, AudioData, AudioFormat,
        AuthClaims, AuthProvider, AuthProviderConfig, AutomationProvider, AvailabilitySlot,
        BankAccountDetails, BillingProvider, Booking, BookingRequest, BookingStatus, CalendarEvent,
        CalendarProvider, CardDetails, ChatChoice, ChatChoiceChunk, ChatMessage, ChatMessageDelta,
        ChatRequest, ChatResponse, ChatResponseChunk, CoreError, Customer, CustomerUpdate,
        Database, EmailAddress, EmailAttachment, EmailEvent, EmailEventType, EmailMessage,
        EmailProvider, EmailResult, EmailStatus, EmailTemplate, EventStatus, EventTransparency,
        ExecutionStatus, FeatureFlags, FilterCondition, FilterOperator, FunctionCall,
        FunctionDefinition, GitAuthor, GitCommit, GitFile, GitMergeResult, GitProvider, GitRepo,
        IncomingSMS, Invoice, InvoiceItem, InvoiceRequest, InvoiceStatus, LLMProvider, MessageRole,
        MetadataFilter, ModelInfo, PaymentMethod, PaymentMethodRequest, PaymentType, PlanTier,
        ProviderConfig, ProviderRegistry, ProviderResult, RecurrenceFrequency, RecurrenceRule,
        Reminder, ReminderMethod, ResourceLimits, RetryPolicy, SMSMessage, SMSProvider, SMSResult,
        SMSStatus, SMSStatusResponse, SearchResult, StepExecution, StorageObject, StorageProvider,
        StreamChatResponse, StreamTranscription, Subscription, SubscriptionItem,
        SubscriptionRequest, SubscriptionStatus, SubscriptionUpdate, TenantConfig, TenantContext,
        TenantData, TenantInfo, TenantManager, TokenPair, Tool, ToolCall, ToolChoice,
        TranscriptionResult, TranscriptionSegment, Usage, UserInfo, UserUpdates, VectorRecord,
        VectorStore, VoiceProvider, Webhook, WebhookConfig, WebhookEvent, Workflow,
        WorkflowDefinition, WorkflowExecution, WorkflowStatus, WorkflowStep, WorkflowTrigger,
    };
}

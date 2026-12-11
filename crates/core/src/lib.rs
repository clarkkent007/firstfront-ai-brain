pub mod config;
pub mod error;
pub mod registry;
pub mod tenant;
pub mod traits;

pub use config::{TenantConfig, ProviderConfig, TenantInfo, PlanTier, FeatureFlags, ResourceLimits};
pub use error::{CoreError, Result};
pub use registry::ProviderRegistry;
pub use tenant::{TenantManager, TenantData};
pub use traits::{
    AuthProvider, AuthClaims, TokenPair, UserInfo, UserUpdates,
    Database, Transaction,
    VectorStore, VectorRecord, SearchResult, MetadataFilter, FilterCondition, FilterOperator,
    LLMProvider, ChatRequest, ChatMessage, MessageRole, ToolCall, FunctionCall, Tool, ToolChoice, FunctionDefinition,
    ChatResponse, ChatChoice, Usage, StreamChatResponse, ChatResponseChunk, ChatChoiceChunk, ChatMessageDelta, ModelInfo,
    VoiceProvider, AudioFormat, TranscriptionResult, TranscriptionSegment, StreamTranscription, AudioData,
    EmailProvider, EmailMessage, EmailAddress, EmailAttachment, EmailResult, EmailStatus, EmailTemplate, EmailEvent, EmailEventType,
    SMSProvider, SMSMessage, SMSResult, SMSStatus, IncomingSMS,
    AutomationProvider, WorkflowDefinition, WorkflowTrigger, WorkflowStep, RetryPolicy, Workflow, WorkflowStatus, WorkflowExecution, StepExecution, ExecutionStatus, WebhookConfig, Webhook,
    StorageProvider, StorageObject,
    CalendarProvider, CalendarEvent, Attendee, AttendeeStatus, AttendeeResponseStatus, RecurrenceRule, RecurrenceFrequency, Reminder, ReminderMethod, EventStatus, EventTransparency, AvailabilitySlot, BookingRequest, Booking, BookingStatus,
    BillingProvider, Customer, CustomerUpdate, Address, SubscriptionRequest, Subscription, SubscriptionStatus, SubscriptionItem, SubscriptionUpdate, InvoiceRequest, Invoice, InvoiceStatus, InvoiceItem, PaymentMethodRequest, PaymentType, CardDetails, BankAccountDetails, PaymentMethod, WebhookEvent,
    GitProvider, GitRepo, GitFile, GitCommit, GitAuthor, GitMergeResult,
    TenantContext,
    ProviderResult,
};

pub mod prelude {
    pub use crate::{
        AuthProvider, AuthClaims, TokenPair, UserInfo, UserUpdates,
        Database, Transaction,
        VectorStore, VectorRecord, SearchResult, MetadataFilter, FilterCondition, FilterOperator,
        LLMProvider, ChatRequest, ChatMessage, MessageRole, ToolCall, FunctionCall, Tool, ToolChoice, FunctionDefinition,
        ChatResponse, ChatChoice, Usage, StreamChatResponse, ChatResponseChunk, ChatChoiceChunk, ChatMessageDelta, ModelInfo,
        VoiceProvider, AudioFormat, TranscriptionResult, TranscriptionSegment, StreamTranscription, AudioData,
        EmailProvider, EmailMessage, EmailAddress, EmailAttachment, EmailResult, EmailStatus, EmailTemplate, EmailEvent, EmailEventType,
        SMSProvider, SMSMessage, SMSResult, SMSStatus, IncomingSMS,
        AutomationProvider, WorkflowDefinition, WorkflowTrigger, WorkflowStep, RetryPolicy, Workflow, WorkflowStatus, WorkflowExecution, StepExecution, ExecutionStatus, WebhookConfig, Webhook,
        StorageProvider, StorageObject,
        CalendarProvider, CalendarEvent, Attendee, AttendeeStatus, AttendeeResponseStatus, RecurrenceRule, RecurrenceFrequency, Reminder, ReminderMethod, EventStatus, EventTransparency, AvailabilitySlot, BookingRequest, Booking, BookingStatus,
        BillingProvider, Customer, CustomerUpdate, Address, SubscriptionRequest, Subscription, SubscriptionStatus, SubscriptionItem, SubscriptionUpdate, InvoiceRequest, Invoice, InvoiceStatus, InvoiceItem, PaymentMethodRequest, PaymentType, CardDetails, BankAccountDetails, PaymentMethod, WebhookEvent,
        GitProvider, GitRepo, GitFile, GitCommit, GitAuthor, GitMergeResult,
        TenantContext,
        ProviderResult, CoreError,
        TenantConfig, ProviderConfig, TenantInfo, PlanTier, FeatureFlags, ResourceLimits,
        TenantManager, TenantData,
        ProviderRegistry,
    };
}
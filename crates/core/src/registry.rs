use crate::config::*;
use crate::traits::*;
use std::sync::Arc;

#[derive(Default)]
pub struct ProviderRegistry {
    pub auth: Option<Arc<dyn AuthProvider>>,
    pub vector: Option<Arc<dyn VectorStore>>,
    pub llm: Option<Arc<dyn LLMProvider>>,
    pub voice: Option<Arc<dyn VoiceProvider>>,
    pub email: Option<Arc<dyn EmailProvider>>,
    pub sms: Option<Arc<dyn SMSProvider>>,
    pub automation: Option<Arc<dyn AutomationProvider>>,
    pub storage: Option<Arc<dyn StorageProvider>>,
    pub calendar: Option<Arc<dyn CalendarProvider>>,
    pub billing: Option<Arc<dyn BillingProvider>>,
    pub git: Option<Arc<dyn GitProvider>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tenant_context(&self, _tenant_config: &TenantConfig) -> TenantContext {
        TenantContext::new(
            _tenant_config.tenant.id.clone(),
            _tenant_config.tenant.name.clone(),
            format!("{:?}", _tenant_config.tenant.plan).to_lowercase(),
        )
    }
}

// ProviderRegistry is assembled by the application layer (api/cli).
// Core only defines traits; providers implement them; the app wires them together.

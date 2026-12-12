#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::{
    CoreError, EmailMessage, EmailProvider, EmailResult, ProviderResult, TenantContext,
};
use std::sync::Arc;

pub struct PostalProvider {
    config: firstfront_core::config::PostalConfig,
}

impl PostalProvider {
    pub async fn new(config: &firstfront_core::config::PostalConfig) -> ProviderResult<Self> {
        Ok(Self {
            config: config.clone(),
        })
    }
}

#[async_trait]
impl EmailProvider for PostalProvider {
    async fn send(
        &self,
        _email: EmailMessage,
        _tenant: &TenantContext,
    ) -> ProviderResult<EmailResult> {
        Ok(EmailResult {
            id: "0".to_string(),
            status: firstfront_core::EmailStatus::Queued,
            message_id: None,
            error: None,
        })
    }

    async fn send_batch(
        &self,
        _emails: Vec<EmailMessage>,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<EmailResult>> {
        Ok(vec![])
    }

    async fn get_templates(
        &self,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<firstfront_core::EmailTemplate>> {
        Ok(vec![])
    }

    async fn create_template(
        &self,
        _template: firstfront_core::EmailTemplate,
        _tenant: &TenantContext,
    ) -> ProviderResult<firstfront_core::EmailTemplate> {
        Err(CoreError::Email("Template creation not supported".into()))
    }

    async fn track_event(
        &self,
        _event: firstfront_core::EmailEvent,
        _tenant: &TenantContext,
    ) -> ProviderResult<()> {
        Ok(())
    }

    fn provider_name(&self) -> &'static str {
        "postal"
    }
}

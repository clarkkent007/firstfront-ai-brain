use firstfront_core::{
    CoreError, EmailMessage, EmailProvider, ProviderResult, SMSMessage, SMSProvider, TenantContext,
};
use firstfront_email_postal::PostalProvider;
use firstfront_sms_gammu::GammuProvider;
use std::sync::Arc;

pub struct CommsModule {
    email: Arc<PostalProvider>,
    sms: Arc<GammuProvider>,
}

impl CommsModule {
    pub fn new(email: Arc<PostalProvider>, sms: Arc<GammuProvider>) -> Self {
        Self { email, sms }
    }

    pub async fn send_email(
        &self,
        message: EmailMessage,
        tenant: &TenantContext,
    ) -> ProviderResult<()> {
        self.email.send(message, tenant).await?;
        Ok(())
    }

    pub async fn send_sms(
        &self,
        message: SMSMessage,
        tenant: &TenantContext,
    ) -> ProviderResult<()> {
        self.sms.send(message, tenant).await?;
        Ok(())
    }

    pub async fn send_bulk_email(
        &self,
        messages: Vec<EmailMessage>,
        tenant: &TenantContext,
    ) -> ProviderResult<()> {
        self.email.send_batch(messages, tenant).await?;
        Ok(())
    }

    pub async fn send_bulk_sms(
        &self,
        messages: Vec<SMSMessage>,
        tenant: &TenantContext,
    ) -> ProviderResult<()> {
        self.sms.send_batch(messages, tenant).await?;
        Ok(())
    }
}

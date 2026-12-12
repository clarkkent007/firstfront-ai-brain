use firstfront_core::{
    CoreError, Customer, Invoice, InvoiceRequest, ProviderResult, Subscription,
    SubscriptionRequest, TenantContext,
};

#[derive(Default)]
pub struct BillingModule;

impl BillingModule {
    pub fn new() -> Self {
        Self
    }

    pub async fn create_customer(
        &self,
        _customer: Customer,
        _tenant: &TenantContext,
    ) -> ProviderResult<Customer> {
        Err(CoreError::Billing("Billing not implemented".into()))
    }

    pub async fn create_subscription(
        &self,
        _subscription: SubscriptionRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<Subscription> {
        Err(CoreError::Billing("Billing not implemented".into()))
    }

    pub async fn create_invoice(
        &self,
        _invoice: InvoiceRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<Invoice> {
        Err(CoreError::Billing("Billing not implemented".into()))
    }

    pub async fn handle_webhook(
        &self,
        _payload: &[u8],
        _signature: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<firstfront_core::WebhookEvent> {
        Err(CoreError::Billing("Billing not implemented".into()))
    }
}

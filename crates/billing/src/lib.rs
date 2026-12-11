use firstfront_billing_stripe::StripeProvider;
use firstfront_core::{
    BillingProvider, CoreError, Customer, CustomerUpdate, Invoice, InvoiceRequest, PaymentMethod,
    PaymentMethodRequest, ProviderResult, Subscription, SubscriptionRequest, SubscriptionUpdate,
    TenantContext,
};
use std::sync::Arc;

pub struct BillingModule {
    provider: Arc<StripeProvider>,
}

impl BillingModule {
    pub fn new(provider: Arc<StripeProvider>) -> Self {
        Self { provider }
    }

    pub async fn create_customer(
        &self,
        customer: Customer,
        tenant: &TenantContext,
    ) -> ProviderResult<Customer> {
        self.provider.create_customer(customer, tenant).await
    }

    pub async fn create_subscription(
        &self,
        subscription: SubscriptionRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Subscription> {
        self.provider
            .create_subscription(subscription, tenant)
            .await
    }

    pub async fn create_invoice(
        &self,
        invoice: InvoiceRequest,
        tenant: &TenantContext,
    ) -> ProviderResult<Invoice> {
        self.provider.create_invoice(invoice, tenant).await
    }

    pub async fn handle_webhook(
        &self,
        payload: &[u8],
        signature: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<firstfront_core::WebhookEvent> {
        self.provider
            .handle_webhook(payload, signature, tenant)
            .await
    }
}

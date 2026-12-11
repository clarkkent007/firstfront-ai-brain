use firstfront_automation_windmill::WindmillProvider;
use firstfront_core::{
    AutomationProvider, CoreError, ProviderResult, TenantContext, Webhook, WebhookConfig, Workflow,
    WorkflowDefinition, WorkflowExecution,
};
use std::sync::Arc;

pub struct AutomationModule {
    provider: Arc<WindmillProvider>,
}

impl AutomationModule {
    pub fn new(provider: Arc<WindmillProvider>) -> Self {
        Self { provider }
    }

    pub async fn create_workflow(
        &self,
        workflow: WorkflowDefinition,
        tenant: &TenantContext,
    ) -> ProviderResult<Workflow> {
        self.provider.create_workflow(workflow, tenant).await
    }

    pub async fn get_workflow(
        &self,
        id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<Workflow>> {
        self.provider.get_workflow(id, tenant).await
    }

    pub async fn execute_workflow(
        &self,
        id: &str,
        input: serde_json::Value,
        tenant: &TenantContext,
    ) -> ProviderResult<WorkflowExecution> {
        self.provider.execute_workflow(id, input, tenant).await
    }

    pub async fn list_workflows(&self, tenant: &TenantContext) -> ProviderResult<Vec<Workflow>> {
        self.provider.list_workflows(tenant).await
    }

    pub async fn register_webhook(
        &self,
        workflow_id: &str,
        webhook: WebhookConfig,
        tenant: &TenantContext,
    ) -> ProviderResult<Webhook> {
        self.provider
            .register_webhook(workflow_id, webhook, tenant)
            .await
    }
}

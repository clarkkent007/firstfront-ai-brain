use firstfront_core::{
    AutomationProvider, CoreError, ProviderResult, TenantContext, Webhook, WebhookConfig, Workflow,
    WorkflowDefinition, WorkflowExecution,
};
use std::sync::Arc;

pub struct AutomationModule;

impl AutomationModule {
    pub fn new() -> Self {
        Self
    }

    pub async fn create_workflow(
        &self,
        _workflow: WorkflowDefinition,
        _tenant: &TenantContext,
    ) -> ProviderResult<Workflow> {
        Err(CoreError::Automation("Automation not implemented".into()))
    }

    pub async fn get_workflow(
        &self,
        _id: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<Option<Workflow>> {
        Err(CoreError::Automation("Automation not implemented".into()))
    }

    pub async fn execute_workflow(
        &self,
        _id: &str,
        _input: serde_json::Value,
        _tenant: &TenantContext,
    ) -> ProviderResult<WorkflowExecution> {
        Err(CoreError::Automation("Automation not implemented".into()))
    }

    pub async fn list_workflows(&self, _tenant: &TenantContext) -> ProviderResult<Vec<Workflow>> {
        Ok(vec![])
    }

    pub async fn register_webhook(
        &self,
        _workflow_id: &str,
        _webhook: WebhookConfig,
        _tenant: &TenantContext,
    ) -> ProviderResult<Webhook> {
        Err(CoreError::Automation("Automation not implemented".into()))
    }
}

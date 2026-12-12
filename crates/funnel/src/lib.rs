use firstfront_core::{ProviderResult, TenantContext};
use std::sync::Arc;

pub struct FunnelModule;

impl FunnelModule {
    pub fn new() -> Self {
        Self
    }

    pub async fn publish_page(
        &self,
        _page_id: &str,
        _html: String,
        _tenant: &TenantContext,
    ) -> ProviderResult<String> {
        Ok("https://example.com/page".to_string())
    }

    pub async fn get_page(
        &self,
        _page_id: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<Option<String>> {
        Ok(None)
    }
}

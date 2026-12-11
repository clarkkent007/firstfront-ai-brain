use firstfront_core::{CoreError, ProviderResult, StorageProvider, TenantContext};
use firstfront_storage_minio::MinIOProvider;
use std::sync::Arc;

pub struct FunnelModule {
    storage: Arc<MinIOProvider>,
}

impl FunnelModule {
    pub fn new(storage: Arc<MinIOProvider>) -> Self {
        Self { storage }
    }

    pub async fn publish_page(
        &self,
        page_id: &str,
        html: String,
        tenant: &TenantContext,
    ) -> ProviderResult<String> {
        let key = format!("pages/{}/index.html", page_id);
        let object = self
            .storage
            .upload(&key, html.as_bytes(), "text/html", tenant)
            .await?;
        Ok(format!("https://{}/{}", tenant.tenant_id, object.key))
    }

    pub async fn get_page(
        &self,
        page_id: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<Option<String>> {
        let key = format!("pages/{}/index.html", page_id);
        match self.storage.download(&key, tenant).await {
            Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).to_string())),
            Err(_) => Ok(None),
        }
    }
}

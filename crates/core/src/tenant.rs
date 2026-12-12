use crate::config::TenantConfig;
use crate::error::CoreError;
use crate::traits::TenantContext;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

pub struct TenantManager {
    tenants: DashMap<String, Arc<TenantData>>,
}

pub struct TenantData {
    config: TenantConfig,
    context: TenantContext,
}

impl TenantManager {
    pub fn new() -> Self {
        Self {
            tenants: DashMap::new(),
        }
    }

    pub fn register(&self, config: TenantConfig) -> Result<Arc<TenantData>, CoreError> {
        config.validate()?;
        let context = TenantContext::new(
            config.tenant.id.clone(),
            config.tenant.name.clone(),
            format!("{:?}", config.tenant.plan).to_lowercase(),
        );
        let data = Arc::new(TenantData { config, context });
        self.tenants
            .insert(data.config.tenant.id.clone(), data.clone());
        Ok(data)
    }

    pub fn get(&self, tenant_id: &str) -> Option<Arc<TenantData>> {
        self.tenants.get(tenant_id).map(|v| v.clone())
    }

    pub fn remove(&self, tenant_id: &str) -> bool {
        self.tenants.remove(tenant_id).is_some()
    }

    pub fn list(&self) -> Vec<Arc<TenantData>> {
        self.tenants.iter().map(|v| v.clone()).collect()
    }

    pub fn update_config(&self, tenant_id: &str, config: TenantConfig) -> Result<(), CoreError> {
        config.validate()?;
        if let Some(mut entry) = self.tenants.get_mut(tenant_id) {
            let context = TenantContext::new(
                config.tenant.id.clone(),
                config.tenant.name.clone(),
                format!("{:?}", config.tenant.plan).to_lowercase(),
            );
            let new_data = Arc::new(TenantData { config, context });
            *entry = new_data;
            Ok(())
        } else {
            Err(CoreError::TenantNotFound(tenant_id.to_string()))
        }
    }
}

impl TenantData {
    pub fn config(&self) -> &TenantConfig {
        &self.config
    }

    pub fn context(&self) -> &TenantContext {
        &self.context
    }
}

impl Default for TenantManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{
        FeatureFlags, PlanTier, ProviderConfig, ResourceLimits, TenantConfig, TenantInfo,
    };

    fn test_config() -> TenantConfig {
        TenantConfig {
            tenant: TenantInfo {
                id: "test-tenant".to_string(),
                name: "Test Tenant".to_string(),
                plan: PlanTier::Pro,
                domain: None,
                logo_url: None,
                timezone: "UTC".to_string(),
                locale: "en".to_string(),
            },
            providers: ProviderConfig::default(),
            features: FeatureFlags::default(),
            limits: ResourceLimits::default(),
        }
    }

    #[test]
    fn test_tenant_registration() {
        let manager = TenantManager::new();
        let config = test_config();
        let data = manager.register(config).unwrap();
        assert_eq!(data.config().tenant.id, "test-tenant");
        assert!(manager.get("test-tenant").is_some());
    }

    #[test]
    fn test_tenant_removal() {
        let manager = TenantManager::new();
        let config = test_config();
        manager.register(config).unwrap();
        assert!(manager.remove("test-tenant"));
        assert!(manager.get("test-tenant").is_none());
    }
}

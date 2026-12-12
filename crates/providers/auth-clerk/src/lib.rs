#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::config::ClerkConfig;
use firstfront_core::{
    AuthClaims, AuthProvider, CoreError, ProviderResult, TenantContext, TokenPair, UserInfo,
    UserUpdates,
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

pub struct ClerkProvider {
    config: ClerkConfig,
    client: Client,
}

impl ClerkProvider {
    pub async fn new(config: &ClerkConfig) -> ProviderResult<Self> {
        let client = Client::new();

        Ok(Self {
            config: config.clone(),
            client,
        })
    }
}

#[async_trait]
impl AuthProvider for ClerkProvider {
    async fn validate_token(
        &self,
        _token: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<AuthClaims> {
        Err(CoreError::Auth("Token validation not implemented".into()))
    }

    async fn refresh_token(
        &self,
        _refresh_token: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<TokenPair> {
        Err(CoreError::Auth("Clerk handles refresh internally".into()))
    }

    async fn revoke_token(&self, _token: &str, _tenant: &TenantContext) -> ProviderResult<()> {
        Ok(())
    }

    async fn get_user(&self, _user_id: &str, _tenant: &TenantContext) -> ProviderResult<UserInfo> {
        Err(CoreError::Auth("User lookup not implemented".into()))
    }

    async fn create_user(
        &self,
        _email: &str,
        _password: &str,
        _tenant: &TenantContext,
    ) -> ProviderResult<UserInfo> {
        Err(CoreError::Auth("User creation not implemented".into()))
    }

    async fn update_user(
        &self,
        _user_id: &str,
        _updates: UserUpdates,
        _tenant: &TenantContext,
    ) -> ProviderResult<UserInfo> {
        Err(CoreError::Auth("User update not implemented".into()))
    }

    async fn delete_user(&self, _user_id: &str, _tenant: &TenantContext) -> ProviderResult<()> {
        Ok(())
    }

    async fn list_users(
        &self,
        _tenant: &TenantContext,
        _limit: u32,
        _offset: u32,
    ) -> ProviderResult<Vec<UserInfo>> {
        Ok(vec![])
    }

    fn provider_name(&self) -> &'static str {
        "clerk"
    }
}

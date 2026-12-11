use crate::config::ClerkConfig;
use async_trait::async_trait;
use firstfront_core::{
    AuthClaims, AuthProvider, CoreError, ProviderResult, TenantContext, TokenPair, UserInfo,
    UserUpdates,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use reqwest::Client;
use std::sync::Arc;

pub struct ClerkProvider {
    config: ClerkConfig,
    client: Client,
    jwks: Arc<tokio::sync::RwLock<Option<jsonwebtoken::jwk::JwkSet>>>,
}

impl ClerkProvider {
    pub async fn new(config: &ClerkConfig) -> ProviderResult<Self> {
        let client = Client::new();

        // Test connection
        let url = format!(
            "{}/v1/me",
            config.api_url.as_deref().unwrap_or("https://api.clerk.com")
        );
        let response = client
            .get(&url)
            .bearer_auth(&config.secret_key)
            .send()
            .await
            .map_err(|e| CoreError::Auth(format!("Failed to connect to Clerk: {}", e)))?;

        if !response.status().is_success() {
            return Err(CoreError::Auth("Clerk authentication failed".into()));
        }

        Ok(Self {
            config: config.clone(),
            client,
            jwks: Arc::new(tokio::sync::RwLock::new(None)),
        })
    }

    async fn get_jwks(&self) -> ProviderResult<jsonwebtoken::jwk::JwkSet> {
        let mut jwks_guard = self.jwks.write().await;
        if let Some(jwks) = jwks_guard.as_ref() {
            return Ok(jwks.clone());
        }

        let url = format!(
            "{}/.well-known/jwks.json",
            config.api_url.as_deref().unwrap_or("https://api.clerk.com")
        );
        let jwks = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| CoreError::Auth(format!("Failed to fetch JWKS: {}", e)))?
            .json()
            .await
            .map_err(|e| CoreError::Auth(format!("Failed to parse JWKS: {}", e)))?;

        *jwks_guard = Some(jwks.clone());
        Ok(jwks)
    }
}

#[async_trait]
impl AuthProvider for ClerkProvider {
    async fn validate_token(
        &self,
        token: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<AuthClaims> {
        let jwks = self.get_jwks().await?;
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&[tenant.tenant_id.clone()]);

        let token_data =
            decode::<AuthClaims>(token, &DecodingKey::from_jwk_set(&jwks), &validation)
                .map_err(|e| CoreError::Auth(format!("Invalid token: {}", e)))?;

        Ok(token_data.claims)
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

    async fn get_user(&self, user_id: &str, tenant: &TenantContext) -> ProviderResult<UserInfo> {
        let url = format!(
            "{}/v1/users/{}",
            self.config
                .api_url
                .as_deref()
                .unwrap_or("https://api.clerk.com"),
            user_id
        );
        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.config.secret_key)
            .send()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;

        let user: serde_json::Value = response
            .json()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;

        Ok(UserInfo {
            id: user["id"].as_str().unwrap_or("").to_string(),
            email: user["email_addresses"][0]["email_address"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            name: user["first_name"]
                .as_str()
                .map(|s| format!("{} {}", s, user["last_name"].as_str().unwrap_or(""))),
            avatar_url: user["image_url"].as_str().map(|s| s.to_string()),
            roles: vec![],
            metadata: serde_json::from_value(user["public_metadata"].clone()).unwrap_or_default(),
            created_at: chrono::DateTime::parse_from_rfc3339(
                user["created_at"].as_str().unwrap_or(""),
            )
            .unwrap_or_default()
            .with_timezone(&chrono::Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(
                user["updated_at"].as_str().unwrap_or(""),
            )
            .unwrap_or_default()
            .with_timezone(&chrono::Utc),
            last_login: None,
            is_active: !user["banned"].as_bool().unwrap_or(false),
        })
    }

    async fn create_user(
        &self,
        email: &str,
        password: &str,
        tenant: &TenantContext,
    ) -> ProviderResult<UserInfo> {
        let url = format!(
            "{}/v1/users",
            self.config
                .api_url
                .as_deref()
                .unwrap_or("https://api.clerk.com")
        );
        let payload = serde_json::json!({
            "email_address": [email],
            "password": password,
            "public_metadata": { "tenant_id": tenant.tenant_id }
        });

        let response = self
            .client
            .post(&url)
            .bearer_auth(&self.config.secret_key)
            .json(&payload)
            .send()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;

        self.get_user(
            &response.json::<serde_json::Value>().await.unwrap()["id"]
                .as_str()
                .unwrap(),
            tenant,
        )
        .await
    }

    async fn update_user(
        &self,
        user_id: &str,
        updates: UserUpdates,
        tenant: &TenantContext,
    ) -> ProviderResult<UserInfo> {
        let url = format!(
            "{}/v1/users/{}",
            self.config
                .api_url
                .as_deref()
                .unwrap_or("https://api.clerk.com"),
            user_id
        );
        let mut payload = serde_json::json!({});

        if let Some(email) = updates.email {
            payload["email_address"] = serde_json::json!([email]);
        }
        if let Some(name) = updates.name {
            let parts: Vec<&str> = name.split(' ').collect();
            if !parts.is_empty() {
                payload["first_name"] = serde_json::json!(parts[0]);
            }
            if parts.len() > 1 {
                payload["last_name"] = serde_json::json!(parts[1..].join(" "));
            }
        }
        if let Some(metadata) = updates.metadata {
            payload["public_metadata"] = serde_json::to_value(metadata).unwrap();
        }

        let response = self
            .client
            .patch(&url)
            .bearer_auth(&self.config.secret_key)
            .json(&payload)
            .send()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;

        self.get_user(user_id, tenant).await
    }

    async fn delete_user(&self, user_id: &str, tenant: &TenantContext) -> ProviderResult<()> {
        let url = format!(
            "{}/v1/users/{}",
            self.config
                .api_url
                .as_deref()
                .unwrap_or("https://api.clerk.com"),
            user_id
        );
        self.client
            .delete(&url)
            .bearer_auth(&self.config.secret_key)
            .send()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;
        Ok(())
    }

    async fn list_users(
        &self,
        tenant: &TenantContext,
        limit: u32,
        offset: u32,
    ) -> ProviderResult<Vec<UserInfo>> {
        let url = format!(
            "{}/v1/users?limit={}&offset={}",
            self.config
                .api_url
                .as_deref()
                .unwrap_or("https://api.clerk.com"),
            limit,
            offset
        );
        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.config.secret_key)
            .send()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;

        let users: Vec<serde_json::Value> = response
            .json()
            .await
            .map_err(|e| CoreError::Auth(e.to_string()))?;

        Ok(users
            .into_iter()
            .map(|u| UserInfo {
                id: u["id"].as_str().unwrap_or("").to_string(),
                email: u["email_addresses"][0]["email_address"]
                    .as_str()
                    .unwrap_or("")
                    .to_string(),
                name: u["first_name"]
                    .as_str()
                    .map(|s| format!("{} {}", s, u["last_name"].as_str().unwrap_or(""))),
                avatar_url: u["image_url"].as_str().map(|s| s.to_string()),
                roles: vec![],
                metadata: serde_json::from_value(u["public_metadata"].clone()).unwrap_or_default(),
                created_at: chrono::DateTime::parse_from_rfc3339(
                    u["created_at"].as_str().unwrap_or(""),
                )
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
                updated_at: chrono::DateTime::parse_from_rfc3339(
                    u["updated_at"].as_str().unwrap_or(""),
                )
                .unwrap_or_default()
                .with_timezone(&chrono::Utc),
                last_login: None,
                is_active: !u["banned"].as_bool().unwrap_or(false),
            })
            .collect())
    }

    fn provider_name(&self) -> &'static str {
        "clerk"
    }
}

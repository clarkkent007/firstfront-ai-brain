use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone)]
pub struct ApiClient {
    client: Client,
    base_url: String,
    token: Option<String>,
}

impl ApiClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            token: None,
        }
    }

    pub fn with_token(mut self, token: String) -> Self {
        self.token = Some(token);
        self
    }

    fn auth_header(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(token) = &self.token {
            headers.insert(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {}", token).parse().unwrap(),
            );
        }
        headers.insert(
            reqwest::header::CONTENT_TYPE,
            "application/json".parse().unwrap(),
        );
        headers
    }

    // Chat
    pub async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, String> {
        let url = format!("{}/api/v1/chat", self.base_url);
        let response = self
            .client
            .post(&url)
            .headers(self.auth_header())
            .json(&request)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("API error: {}", response.status()));
        }

        response.json().await.map_err(|e| e.to_string())
    }

    // Voice
    pub async fn voice_toggle(
        &self,
        tenant_id: &str,
        action: &str,
    ) -> Result<VoiceResponse, String> {
        let url = format!("{}/api/v1/voice/toggle", self.base_url);
        let response = self
            .client
            .post(&url)
            .headers(self.auth_header())
            .header("X-Tenant-ID", tenant_id)
            .json(&serde_json::json!({ "action": action }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        response.json().await.map_err(|e| e.to_string())
    }

    // Brain
    pub async fn get_brain_context(&self, tenant_id: &str) -> Result<BrainContextResponse, String> {
        let url = format!("{}/api/v1/brain/context", self.base_url);
        let response = self
            .client
            .get(&url)
            .headers(self.auth_header())
            .header("X-Tenant-ID", tenant_id)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        response.json().await.map_err(|e| e.to_string())
    }

    pub async fn get_brain_files(&self, tenant_id: &str) -> Result<Vec<BrainFile>, String> {
        let url = format!("{}/api/v1/brain/files", self.base_url);
        let response = self
            .client
            .get(&url)
            .headers(self.auth_header())
            .header("X-Tenant-ID", tenant_id)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        response.json().await.map_err(|e| e.to_string())
    }

    pub async fn create_brain_file(
        &self,
        tenant_id: &str,
        file: BrainFileRequest,
    ) -> Result<BrainFile, String> {
        let url = format!("{}/api/v1/brain/files", self.base_url);
        let response = self
            .client
            .post(&url)
            .headers(self.auth_header())
            .header("X-Tenant-ID", tenant_id)
            .json(&file)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        response.json().await.map_err(|e| e.to_string())
    }

    // CRM
    pub async fn list_contacts(
        &self,
        tenant_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<Contact>, String> {
        let url = format!(
            "{}/api/v1/crm/contacts?limit={}&offset={}",
            self.base_url, limit, offset
        );
        let response = self
            .client
            .get(&url)
            .headers(self.auth_header())
            .header("X-Tenant-ID", tenant_id)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        response.json().await.map_err(|e| e.to_string())
    }

    pub async fn create_contact(
        &self,
        tenant_id: &str,
        contact: CreateContact,
    ) -> Result<Contact, String> {
        let url = format!("{}/api/v1/crm/contacts", self.base_url);
        let response = self
            .client
            .post(&url)
            .headers(self.auth_header())
            .header("X-Tenant-ID", tenant_id)
            .json(&contact)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        response.json().await.map_err(|e| e.to_string())
    }

    // Health
    pub async fn health(&self) -> Result<HealthResponse, String> {
        let url = format!("{}/api/v1/health", self.base_url);
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        response.json().await.map_err(|e| e.to_string())
    }
}

#[derive(Serialize, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: Option<bool>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub message: String,
    pub model: String,
    pub usage: Option<Usage>,
    pub created: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Serialize, Deserialize)]
pub struct VoiceResponse {
    pub recording: bool,
    pub transcription: Option<TranscriptionResponse>,
}

#[derive(Serialize, Deserialize)]
pub struct TranscriptionResponse {
    pub text: String,
    pub language: String,
    pub duration: f32,
    pub segments: Vec<SegmentResponse>,
}

#[derive(Serialize, Deserialize)]
pub struct SegmentResponse {
    pub start: f32,
    pub end: f32,
    pub text: String,
}

#[derive(Serialize, Deserialize)]
pub struct BrainContextResponse {
    pub prompt: String,
    pub tenant_id: String,
}

#[derive(Serialize, Deserialize)]
pub struct BrainFile {
    pub path: String,
    pub content: String,
    pub last_modified: String,
    pub metadata: serde_json::Value,
}

#[derive(Serialize, Deserialize)]
pub struct BrainFileRequest {
    pub path: String,
    pub content: String,
}

#[derive(Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
    pub title: Option<String>,
    pub status: String,
    pub source: Option<String>,
    pub tags: serde_json::Value,
    pub custom_fields: serde_json::Value,
    pub metadata: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize)]
pub struct CreateContact {
    pub email: Option<String>,
    pub phone: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company: Option<String>,
    pub title: Option<String>,
    pub status: Option<String>,
    pub source: Option<String>,
    pub tags: Option<serde_json::Value>,
    pub custom_fields: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub timestamp: String,
    pub version: String,
}

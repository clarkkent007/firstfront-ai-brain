#![allow(unused_imports, dead_code)]
use async_trait::async_trait;
use firstfront_core::config::OllamaConfig;
use firstfront_core::{
    ChatChoice, ChatChoiceChunk, ChatMessage, ChatMessageDelta, ChatRequest, ChatResponse,
    ChatResponseChunk, CoreError, FunctionDefinition, LLMProvider, MessageRole, ModelInfo,
    ProviderResult, StreamChatResponse, TenantContext, Tool, ToolChoice, Usage,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct OllamaProvider {
    config: OllamaConfig,
}

impl OllamaProvider {
    pub async fn new(config: &OllamaConfig) -> ProviderResult<Self> {
        Ok(Self {
            config: config.clone(),
        })
    }
}

#[async_trait]
impl LLMProvider for OllamaProvider {
    async fn chat(
        &self,
        _request: ChatRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<ChatResponse> {
        Err(CoreError::LLM("Ollama chat not implemented".into()))
    }

    async fn stream_chat(
        &self,
        _request: ChatRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<Box<dyn StreamChatResponse>> {
        Err(CoreError::LLM("Ollama stream chat not implemented".into()))
    }

    async fn embed(
        &self,
        _texts: Vec<String>,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<Vec<f32>>> {
        Err(CoreError::LLM("Ollama embed not implemented".into()))
    }

    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        Ok(vec![])
    }

    fn provider_name(&self) -> &'static str {
        "ollama"
    }

    fn max_context_tokens(&self) -> usize {
        self.config.num_ctx.unwrap_or(4096) as usize
    }
}

use crate::config::OllamaConfig;
use async_trait::async_trait;
use firstfront_core::{
    ChatChoice, ChatChoiceChunk, ChatMessage, ChatMessageDelta, ChatRequest, ChatResponse,
    ChatResponseChunk, CoreError, FunctionDefinition, LLMProvider, MessageRole, ModelInfo,
    ProviderResult, StreamChatResponse, TenantContext, Tool, ToolChoice, Usage,
};
use futures::{Stream, StreamExt};
use ollama_rs::{
    generation::chat::{request::ChatMessageRequest, ChatMessage as OllamaChatMessage},
    Ollama,
};
use std::pin::Pin;
use std::sync::Arc;

pub struct OllamaProvider {
    client: Ollama,
    config: OllamaConfig,
}

impl OllamaProvider {
    pub async fn new(config: &OllamaConfig) -> ProviderResult<Self> {
        let client = Ollama::new(config.base_url.clone(), 11434);

        // Verify connection by listing models
        let _ = client
            .list_local_models()
            .await
            .map_err(|e| CoreError::LLM(format!("Failed to connect to Ollama: {}", e)))?;

        Ok(Self {
            client,
            config: config.clone(),
        })
    }

    fn convert_messages(&self, messages: &[ChatMessage]) -> Vec<OllamaChatMessage> {
        messages
            .iter()
            .map(|m| {
                let role = match m.role {
                    MessageRole::System => ollama_rs::generation::chat::MessageRole::System,
                    MessageRole::User => ollama_rs::generation::chat::MessageRole::User,
                    MessageRole::Assistant => ollama_rs::generation::chat::MessageRole::Assistant,
                    MessageRole::Tool => ollama_rs::generation::chat::MessageRole::Tool,
                };
                OllamaChatMessage::new(role, m.content.clone())
            })
            .collect()
    }

    fn convert_tools(
        &self,
        tools: &Option<Vec<Tool>>,
    ) -> Option<Vec<ollama_rs::generation::tools::Tool>> {
        tools.as_ref().map(|t| {
            t.iter()
                .map(|tool| {
                    ollama_rs::generation::tools::Tool::function(
                        tool.function.name.clone(),
                        tool.function.description.clone(),
                        tool.function.parameters.clone(),
                    )
                })
                .collect()
        })
    }
}

#[async_trait]
impl LLMProvider for OllamaProvider {
    async fn chat(
        &self,
        request: ChatRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<ChatResponse> {
        let model = request.model.as_deref().unwrap_or(&self.config.model);
        let messages = self.convert_messages(&request.messages);
        let tools = self.convert_tools(&request.tools);

        let mut chat_request = ChatMessageRequest::new(model.to_string(), messages);

        if let Some(temp) = request.temperature {
            chat_request = chat_request.temperature(temp);
        }
        if let Some(max_tokens) = request.max_tokens {
            chat_request = chat_request.num_predict(max_tokens as i32);
        }
        if let Some(top_p) = request.top_p {
            chat_request = chat_request.top_p(top_p);
        }
        if let Some(tools) = tools {
            chat_request = chat_request.tools(tools);
        }

        let response = self
            .client
            .send_chat_messages(chat_request)
            .await
            .map_err(|e| CoreError::LLM(format!("Ollama chat error: {}", e)))?;

        let usage = response.usage.map(|u| Usage {
            prompt_tokens: u.prompt_eval_count as u32,
            completion_tokens: u.eval_count as u32,
            total_tokens: (u.prompt_eval_count + u.eval_count) as u32,
        });

        Ok(ChatResponse {
            id: Uuid::new_v4().to_string(),
            model: model.to_string(),
            choices: vec![ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: MessageRole::Assistant,
                    content: response.message.content,
                    name: None,
                    tool_calls: None,
                    tool_call_id: None,
                },
                finish_reason: Some(response.done_reason.unwrap_or_else(|| "stop".to_string())),
            }],
            usage,
            created: chrono::Utc::now().timestamp(),
        })
    }

    async fn stream_chat(
        &self,
        request: ChatRequest,
        _tenant: &TenantContext,
    ) -> ProviderResult<Box<dyn StreamChatResponse>> {
        let model = request.model.as_deref().unwrap_or(&self.config.model);
        let messages = self.convert_messages(&request.messages);
        let tools = self.convert_tools(&request.tools);

        let mut chat_request = ChatMessageRequest::new(model.to_string(), messages);

        if let Some(temp) = request.temperature {
            chat_request = chat_request.temperature(temp);
        }
        if let Some(max_tokens) = request.max_tokens {
            chat_request = chat_request.num_predict(max_tokens as i32);
        }
        if let Some(top_p) = request.top_p {
            chat_request = chat_request.top_p(top_p);
        }
        if let Some(tools) = tools {
            chat_request = chat_request.tools(tools);
        }

        let stream = self
            .client
            .send_chat_messages_stream(chat_request)
            .await
            .map_err(|e| CoreError::LLM(format!("Ollama stream error: {}", e)))?;

        let stream = OllamaStreamWrapper {
            stream: Box::pin(stream),
            model: model.to_string(),
            buffer: String::new(),
        };

        Ok(Box::new(stream))
    }

    async fn embed(
        &self,
        texts: Vec<String>,
        _tenant: &TenantContext,
    ) -> ProviderResult<Vec<Vec<f32>>> {
        let model = self.config.model.clone();
        let mut embeddings = Vec::new();

        for text in texts {
            let embedding = self
                .client
                .get_embeddings(model.clone(), text)
                .await
                .map_err(|e| CoreError::LLM(format!("Ollama embedding error: {}", e)))?;
            embeddings.push(embedding);
        }

        Ok(embeddings)
    }

    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        let models = self
            .client
            .list_local_models()
            .await
            .map_err(|e| CoreError::LLM(format!("Failed to list models: {}", e)))?;

        Ok(models
            .into_iter()
            .map(|m| ModelInfo {
                id: m.name.clone(),
                name: m.name,
                owned_by: "ollama".to_string(),
                context_window: self.config.num_ctx.unwrap_or(4096) as usize,
                capabilities: vec!["chat".to_string(), "embeddings".to_string()],
            })
            .collect())
    }

    fn provider_name(&self) -> &'static str {
        "ollama"
    }

    fn max_context_tokens(&self) -> usize {
        self.config.num_ctx.unwrap_or(4096) as usize
    }
}

struct OllamaStreamWrapper {
    stream: Pin<
        Box<
            dyn Stream<
                    Item = Result<
                        ollama_rs::generation::chat::ChatMessageResponse,
                        ollama_rs::error::OllamaError,
                    >,
                > + Send,
        >,
    >,
    model: String,
    buffer: String,
}

impl StreamChatResponse for OllamaStreamWrapper {
    fn is_done(&self) -> bool {
        false // We'll determine this from the stream
    }

    async fn next(&mut self) -> ProviderResult<Option<ChatResponseChunk>> {
        while let Some(result) = self.stream.next().await {
            match result {
                Ok(response) => {
                    self.buffer.push_str(&response.message.content);

                    let chunk = ChatResponseChunk {
                        id: Uuid::new_v4().to_string(),
                        model: self.model.clone(),
                        choices: vec![ChatChoiceChunk {
                            index: 0,
                            delta: ChatMessageDelta {
                                role: Some(MessageRole::Assistant),
                                content: Some(response.message.content),
                                tool_calls: None,
                            },
                            finish_reason: response.done.then(|| {
                                response.done_reason.unwrap_or_else(|| "stop".to_string())
                            }),
                        }],
                        usage: response.usage.map(|u| Usage {
                            prompt_tokens: u.prompt_eval_count as u32,
                            completion_tokens: u.eval_count as u32,
                            total_tokens: (u.prompt_eval_count + u.eval_count) as u32,
                        }),
                    };

                    if response.done {
                        return Ok(Some(chunk));
                    }
                    return Ok(Some(chunk));
                }
                Err(e) => {
                    return Err(CoreError::LLM(format!("Stream error: {}", e)));
                }
            }
        }
        Ok(None)
    }
}

use uuid::Uuid;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::OllamaConfig;

    #[tokio::test]
    #[ignore]
    async fn test_ollama_chat() {
        let config = OllamaConfig {
            base_url: "http://localhost".to_string(),
            model: "llama3.1".to_string(),
            timeout_secs: Some(60),
            num_ctx: Some(4096),
            num_gpu: None,
            num_thread: None,
        };

        let provider = OllamaProvider::new(&config).await.unwrap();

        let request = ChatRequest {
            messages: vec![ChatMessage {
                role: MessageRole::User,
                content: "Hello, world!".to_string(),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            model: None,
            temperature: Some(0.7),
            max_tokens: Some(100),
            top_p: None,
            frequency_penalty: None,
            presence_penalty: None,
            stop: None,
            stream: false,
            tools: None,
            tool_choice: None,
            metadata: None,
        };

        let response = provider
            .chat(
                request,
                &TenantContext::new("test".to_string(), "Test".to_string(), "pro".to_string()),
            )
            .await
            .unwrap();
        assert!(!response.choices.is_empty());
    }
}

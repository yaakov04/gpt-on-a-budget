use async_trait::async_trait;

use super::{ChatMessage, LLM, MessageContent};

pub struct OpenAIProvider {
    api_key: String,
    model: String,
    client: reqwest::Client,
}

impl OpenAIProvider {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl LLM for OpenAIProvider {
    async fn chat(&self, messages: Vec<ChatMessage>) -> Result<ChatMessage, String> {
        let url = "https://api.openai.com/v1/chat/completions";
        let body = serde_json::json!({
            "model": &self.model,
            "messages": messages,
        });

        let response = self
            .client
            .post(url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Failed to send request: {e}"))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_body = response
                .text()
                .await
                .unwrap_or_else(|_| "Failed to read error body".to_string());
            return Err(format!("API request failed with status: {status}. Body: {error_body}"));
        }

        let response_json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {e}"))?;

        let content = response_json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let role = response_json["choices"][0]["message"]["role"]
            .as_str()
            .unwrap_or("assistant")
            .to_string();

        Ok(ChatMessage {
            role,
            content: MessageContent::Text(content),
        })
    }

    async fn stream_chat(
        &self,
        _messages: Vec<ChatMessage>,
    ) -> Result<tokio::sync::mpsc::Receiver<ChatMessage>, String> {
        Err("Streaming not yet implemented for OpenAI".to_string())
    }
}

pub mod openai;

use crate::error::{AppError, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ContentBlock {
    Text { text: String },
    ImageUrl { image_url: ImageUrl },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageUrl {
    url: String,
}

impl MessageContent {
    pub fn validate(&self) -> Result<()> {
        let valid = match self {
            Self::Text(text) => !text.trim().is_empty(),
            Self::Blocks(blocks) => {
                !blocks.is_empty()
                    && blocks.iter().all(|block| match block {
                        ContentBlock::Text { text } => !text.trim().is_empty(),
                        ContentBlock::ImageUrl { image_url } => {
                            let url = &image_url.url;
                            [
                                "data:image/png;base64,",
                                "data:image/jpeg;base64,",
                                "data:image/webp;base64,",
                            ]
                            .iter()
                            .any(|prefix| {
                                url.strip_prefix(prefix)
                                    .is_some_and(|data| !data.is_empty())
                            })
                        }
                    })
            }
        };
        if valid {
            Ok(())
        } else {
            Err(AppError::InvalidInput)
        }
    }
}

#[derive(Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: MessageContent,
}

#[async_trait]
pub trait ChatProvider: Send + Sync {
    async fn chat(&self, model: &str, messages: &[ChatMessage]) -> Result<String>;
}

pub fn resolve(name: &str) -> Result<&'static dyn ChatProvider> {
    match name {
        "openai" => Ok(&openai::OpenAIProvider),
        _ => Err(AppError::ModelMissing),
    }
}

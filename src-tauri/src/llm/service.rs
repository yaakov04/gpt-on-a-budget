use super::providers::{ChatMessage, ChatProvider, MessageContent};
use crate::{
    conversation::{dto::ChatTurn, repository as conversations},
    db::connection::DbPool,
    error::{AppError, Result},
};
use std::{collections::HashSet, sync::Mutex};

pub use super::repository::{get_all, get_default, set_default};

// Reserve the conversation before inference. Dropping the future releases it
// even when an IPC request is cancelled or the provider fails.
#[derive(Default)]
pub struct ActiveChats {
    ids: Mutex<HashSet<i64>>,
}

struct Reservation<'a> {
    active: &'a ActiveChats,
    id: i64,
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.active
            .ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.id);
    }
}

impl ActiveChats {
    pub async fn chat<'a>(
        &self,
        pool: &DbPool,
        conversation_id: i64,
        request_id: &str,
        content: MessageContent,
        resolve: impl FnOnce(&str) -> Result<&'a dyn ChatProvider>,
    ) -> Result<ChatTurn> {
        if request_id.trim().is_empty() || request_id.len() > 128 {
            return Err(AppError::InvalidInput);
        }
        content.validate()?;
        if !self
            .ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(conversation_id)
        {
            return Err(AppError::Busy);
        }
        let _reservation = Reservation {
            active: self,
            id: conversation_id,
        };
        let stored = serde_json::to_string(&content).map_err(|_| AppError::InvalidInput)?;
        if let Some(turn) = conversations::completed_turn(pool, conversation_id, request_id).await?
        {
            return if turn.user.content == stored {
                Ok(turn)
            } else {
                Err(AppError::Conflict)
            };
        }

        let (provider_name, model) =
            super::repository::conversation_model(pool, conversation_id).await?;
        let provider = resolve(&provider_name)?;
        let history = conversations::messages(pool, conversation_id).await?;
        let last_id = history.last().map(|msg| msg.id);
        let mut messages = Vec::with_capacity(history.len() + 1);
        for msg in history {
            if !matches!(msg.role.as_str(), "user" | "assistant") {
                return Err(AppError::InvalidInput);
            }
            // Older databases can contain plain text instead of JSON-encoded content.
            let content = serde_json::from_str::<MessageContent>(&msg.content)
                .unwrap_or(MessageContent::Text(msg.content));
            content.validate()?;
            messages.push(ChatMessage {
                role: msg.role,
                content,
            });
        }
        messages.push(ChatMessage {
            role: "user".into(),
            content,
        });
        let reply = provider.chat(&model, &messages).await?;
        let reply = serde_json::to_string(&reply).map_err(|_| AppError::InvalidResponse)?;
        conversations::save_turn(pool, conversation_id, request_id, last_id, &stored, &reply).await
    }
}

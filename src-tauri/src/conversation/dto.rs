use crate::db::models::message::MessageModel;
use serde::Serialize;

#[derive(Serialize)]
pub struct ChatTurn {
    pub user: MessageModel,
    pub assistant: MessageModel,
}

#[derive(Serialize)]
pub struct ResponseConversationDto {
    pub id: i64,
    pub title: String,
    pub llm_model_id: i64,
    pub created_at: String,
    pub messages: Vec<MessageModel>,
}

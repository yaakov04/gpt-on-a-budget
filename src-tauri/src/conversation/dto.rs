use crate::database_chida::models::message::MessageModel;
use serde::Serialize;


#[derive(Serialize)]
pub struct CreateConversationDto {
    pub title: String,
    pub llm_model_id: i64,
}

#[derive(Serialize)]
pub struct ResponseConversationDto {
    pub id: i64,
    pub title: String,
    pub llm_model_id: i64,
    pub created_at: String,
    pub messages: Vec<MessageModel>,
}

use crate::{
    conversation::{
        dto::{ChatTurn, ResponseConversationDto},
        service as conversations,
    },
    crypto_manager,
    db::{connection::DbPool, models::llm::LlmModel},
    error::Result,
    llm::{
        providers::{self, MessageContent},
        service as models,
    },
};
use tauri::State;

#[tauri::command]
pub async fn get_all_conversation(
    db_pool: State<'_, DbPool>,
) -> Result<Vec<ResponseConversationDto>> {
    conversations::get_all(&db_pool).await
}

#[tauri::command]
pub async fn create_conversation(
    db_pool: State<'_, DbPool>,
    title: String,
    llm_model_id: Option<i64>,
) -> Result<ResponseConversationDto> {
    conversations::create(&db_pool, title, llm_model_id).await
}

#[tauri::command]
pub async fn delete_conversation_by_id(
    db_pool: State<'_, DbPool>,
    conversation_id: i64,
) -> Result<i64> {
    conversations::delete_by_id(&db_pool, conversation_id).await
}

#[tauri::command]
pub async fn get_available_models(db_pool: State<'_, DbPool>) -> Result<Vec<LlmModel>> {
    models::get_all(&db_pool).await
}

#[tauri::command]
pub async fn get_default_model(db_pool: State<'_, DbPool>) -> Result<LlmModel> {
    models::get_default(&db_pool).await
}

#[tauri::command]
pub async fn set_default_model(db_pool: State<'_, DbPool>, model_id: i64) -> Result<()> {
    models::set_default(&db_pool, model_id).await
}

#[tauri::command]
pub async fn chat_with_llm(
    db_pool: State<'_, DbPool>,
    active: State<'_, models::ActiveChats>,
    conversation_id: i64,
    request_id: String,
    content: MessageContent,
) -> Result<ChatTurn> {
    active
        .chat(
            &db_pool,
            conversation_id,
            &request_id,
            content,
            providers::resolve,
        )
        .await
}

#[tauri::command]
pub async fn set_api_key(api_key: String) -> Result<()> {
    crypto_manager::set(api_key).await
}

#[tauri::command]
pub async fn has_api_key() -> Result<bool> {
    crypto_manager::has().await
}

#[tauri::command]
pub async fn delete_api_key() -> Result<()> {
    crypto_manager::delete().await
}

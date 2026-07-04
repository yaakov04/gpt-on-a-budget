use sqlx::SqlitePool;
use tauri::{Manager, State};

use crate::conversation::{self, dto::ResponseConversationDto};
use crate::crypto_manager;
use crate::db::models::llm::LlmModel;
use crate::db::models::message::MessageModel;
use crate::llm;
use crate::llm::providers::ChatMessage;

pub type DbPool = SqlitePool;

#[tauri::command]
pub async fn get_all_conversation(
    db_pool: State<'_, DbPool>
) -> Result<Vec<ResponseConversationDto>, String> {
    conversation::service::get_all(db_pool).await
}

#[tauri::command]
pub async fn create_conversation(
    db_pool: State<'_, DbPool>,
    title: String,
    llm_model_id: i64,
) -> Result<ResponseConversationDto, String> {
    conversation::service::create(db_pool, title, llm_model_id).await
}

#[tauri::command]
pub async fn delete_conversation_by_id(
    db_pool: State<'_, DbPool>,
    conversation_id: i64,
) -> Result<i64, String> {
    conversation::service::delete_by_id(db_pool, conversation_id).await
}

#[tauri::command]
pub async fn add_message(
    db_pool: State<'_, DbPool>,
    conversation_id: i64,
    role: String,
    content: String,
) -> Result<MessageModel, String> {
    conversation::service::add_message(db_pool, conversation_id, role, content).await
}

#[tauri::command]
pub async fn set_api_key(app: tauri::AppHandle, api_key: String) -> Result<(), String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data dir");
    crypto_manager::encrypt_and_save_api_key(app_data_dir, &api_key)
}

#[tauri::command]
pub async fn get_api_key(app: tauri::AppHandle) -> Result<String, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data dir");
    crypto_manager::decrypt_api_key(app_data_dir)
}

#[tauri::command]
pub async fn get_available_models(db_pool: State<'_, DbPool>) -> Result<Vec<LlmModel>, String> {
    llm::service::get_all(db_pool).await
}

#[tauri::command]
pub async fn get_default_model(db_pool: State<'_, DbPool>) -> Result<LlmModel, String> {
    llm::service::get_default(db_pool).await
}

#[tauri::command]
pub async fn set_default_model(
    db_pool: State<'_, DbPool>,
    model_id: i32,
) -> Result<(), String> {
    llm::service::set_default(db_pool, model_id).await
}

#[tauri::command]
pub async fn chat_with_llm(
    app: tauri::AppHandle,
    db_pool: State<'_, DbPool>,
    messages: Vec<ChatMessage>,
) -> Result<ChatMessage, String> {
    let api_key = get_api_key(app.clone()).await?;
    llm::service::chat(db_pool, api_key, messages).await
}

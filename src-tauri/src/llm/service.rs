use sqlx::SqlitePool;
use tauri::State;

use crate::db::models::llm::LlmModel;
use super::providers::{self, ChatMessage};
use super::repository;

pub type DbPool = SqlitePool;

pub async fn get_all(db_pool: State<'_, DbPool>) -> Result<Vec<LlmModel>, String> {
    repository::get_all(&db_pool).await.map_err(|e| {
        log::error!("Error al obtener los modelos: {e}");
        "Error al obtener los modelos".to_string()
    })
}

pub async fn get_default(db_pool: State<'_, DbPool>) -> Result<LlmModel, String> {
    repository::get_default(&db_pool).await.map_err(|e| {
        log::error!("Error al obtener el modelo default: {e}");
        "Error al obtener el modelo default".to_string()
    })
}

pub async fn set_default(db_pool: State<'_, DbPool>, model_id: i32) -> Result<(), String> {
    repository::set_default(&db_pool, model_id).await.map_err(|e| {
        log::error!("Error al establecer el modelo default: {e}");
        "Error al establecer el modelo default".to_string()
    })
}

pub async fn chat(
    db_pool: State<'_, DbPool>,
    api_key: String,
    messages: Vec<ChatMessage>,
) -> Result<ChatMessage, String> {
    let model = get_default(db_pool.clone()).await?;

    let provider = repository::get_provider_by_id(&db_pool, model.provider_id)
        .await
        .map_err(|e| {
            log::error!("Error al obtener el proveedor: {e}");
            "Error al obtener el proveedor".to_string()
        })?;

    let llm = providers::build_provider(&provider.provider_name, api_key, model.model_name.clone())
        .map_err(|e| {
            log::error!("Error al construir el proveedor: {e}");
            e
        })?;

    llm.chat(messages).await
}

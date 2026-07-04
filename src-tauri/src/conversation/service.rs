use sqlx::SqlitePool;
use tauri::State;

use crate::conversation::{
    dto::{CreateConversationDto, ResponseConversationDto},
    repository,
};
use crate::db::models::message::MessageModel;

pub type DbPool = SqlitePool;

pub async fn get_all(db_pool: State<'_, DbPool>) -> Result<Vec<ResponseConversationDto>, String> {
    // obtener todas las conversaciones
    let conversation_raw_results = repository::get_all(&db_pool).await;
    let conversation_results = match conversation_raw_results {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al extraer las conversaciones: {e}");
            return Err("Error al extraer las conversaciones".to_string());
        }
    };

    let mut conversations = Vec::new();

    for conversation in conversation_results {
        // obtener mensajes
        let messages_raw_result =
            repository::get_messages_by_conversation_id(&db_pool, conversation.id).await;

        let messages_result = match messages_raw_result {
            Ok(result) => result,
            Err(e) => {
                log::error!("Error al extraer los mensajes: {e}");
                return Err("Error al extraer las conversaciones".to_string());
            }
        };

        let item = ResponseConversationDto {
            id: conversation.id,
            title: conversation.title,
            llm_model_id: conversation.llm_model_id,
            created_at: conversation.created_at,
            messages: messages_result,
        };
        conversations.push(item);
    }
    Ok(conversations)
}

pub async fn create(
    db_pool: State<'_, DbPool>,
    title: String,
    llm_model_id: i64,
) -> Result<ResponseConversationDto, String> {
    let clone_title = title.clone();
    let create_conversation = CreateConversationDto {
        title: clone_title,
        llm_model_id,
    };

    let created_conversation_raw_result =
        match repository::create(&db_pool, create_conversation).await {
            Ok(result) => {
                log::info!("Conversación creada correctamente");
                Ok(result)
            }
            Err(e) => {
                log::error!("Error al crear conversación: {e}");
                Err(format!("No se pudo crear la conversación: {e}"))
            }
        };

    let created_conversation_id: i64 = match created_conversation_raw_result {
        Ok(result) => result,
        Err(e) => {
            log::error!("Error al crear la conversación {e}");
            return Err(format!("Error al crear la conversacion {e}"));
        }
    };

    let created_conversation = ResponseConversationDto {
        id: created_conversation_id,
        title,
        llm_model_id,
        messages: Vec::new(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    Ok(created_conversation)
}

pub async fn delete_by_id(
    db_pool: State<'_, DbPool>,
    conversation_id: i64,
) -> Result<i64, String> {
    match repository::delete_by_id(&db_pool, conversation_id).await {
        Ok(rows_affected) if rows_affected > 0 => Ok(conversation_id),
        Ok(_) => Err(format!("La conversación {conversation_id} no existe")),
        Err(e) => {
            log::error!("Error al eliminar la conversación {e}");
            Err(format!("Error al eliminar la conversación {e}"))
        }
    }
}

pub async fn add_message(
    db_pool: State<'_, DbPool>,
    conversation_id: i64,
    role: String,
    content: String,
) -> Result<MessageModel, String> {
    repository::add_message(&db_pool, conversation_id, &role, &content)
        .await
        .map_err(|e| {
            log::error!("Error al guardar el mensaje: {e}");
            "Error al guardar el mensaje".to_string()
        })
}

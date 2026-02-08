use sqlx::{Row, SqlitePool};

use crate::conversation::dto::CreateConversationDto;
use crate::database_chida;
use crate::database_chida::models::conversation::ConversationModel;

pub type DbPool = SqlitePool;

pub async fn get_all(db_pool: &DbPool) -> Result<Vec<ConversationModel>, Box<dyn std::error::Error>> {
    let query = r#"
    SELECT id, title, llm_model_id, created_at 
    FROM conversations 
    ORDER BY created_at DESC
    "#;

    let conversation_raw_results = 
    database_chida::connection::execute_query(
        db_pool, 
        query).await;

    let conversation_results = match conversation_raw_results {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return Err(Box::from("Error ejecutando la consulta"));  // Salida temprana en caso de error
        }
    };

    let mut conversations = Vec::new();

    for row in conversation_results {
        let conversation = ConversationModel {
            id: row.get("id"),
            title: row.get("title"),
            llm_model_id: row.get("llm_model_id"),
            created_at: row.get("created_at"),
        };

        conversations.push(conversation);
    }

    Ok(conversations) 
}

pub async fn create(db_pool: &DbPool, create_conversation: CreateConversationDto) -> Result<(), Box<dyn std::error::Error>> {
    let query = r#"
    INSERT INTO conversations
    (title, llm_model_id)
    VALUES(?, ?);
    "#;

    let CreateConversationDto { title, llm_model_id } = create_conversation;

    match database_chida::connection::execute_command_with_params(
        db_pool,
        query,
        |qb| qb.bind(title).bind(llm_model_id),
    ).await {
        Ok(result) if result.rows_affected() == 1 => Ok(()),
        Ok(result) => {
            log::warn!(
                "Insert de conversación afectó {} filas, se esperaba 1",
                result.rows_affected()
            );
            Ok(())
        }
        Err(e) => {
            log::error!("Error al establecer nuevo default: {}", e);
            Err(e)
        }
    }
}

pub async fn delete_by_id(db_pool: &DbPool, conversation_id: i64) -> Result<u64, Box<dyn std::error::Error>> {
    let query = r#"
    DELETE FROM conversations
    WHERE id = ?;
    "#;

    match database_chida::connection::execute_command_with_params(
        db_pool,
        query,
        |qb| qb.bind(conversation_id),
    ).await {
        Ok(result) => Ok(result.rows_affected()),
        Err(e) => {
            log::error!("Error al eliminar conversación {}: {}", conversation_id, e);
            Err(e)
        }
    }
}

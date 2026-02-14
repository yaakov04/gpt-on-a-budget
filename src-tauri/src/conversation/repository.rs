use sqlx::{Row, SqlitePool};

use crate::conversation::dto::CreateConversationDto;
use crate::database_chida;
use crate::database_chida::models::conversation::ConversationModel;
use crate::database_chida::models::message::MessageModel;

pub type DbPool = SqlitePool;

pub async fn get_all(
    db_pool: &DbPool,
) -> Result<Vec<ConversationModel>, Box<dyn std::error::Error + Send + Sync>> {
    let query = r#"
    SELECT id, title, llm_model_id, created_at 
    FROM conversations 
    ORDER BY created_at DESC
    "#;

    let conversation_raw_results = database_chida::connection::execute_query(db_pool, query).await;

    let conversation_results = match conversation_raw_results {
        Ok(rows) => rows,
        Err(e) => {
            log::error!("Error al ejecutar la consulta: {}", e);
            return Err(Box::from("Error ejecutando la consulta")); // Salida temprana en caso de error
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

pub async fn create(
    db_pool: &DbPool,
    create_conversation: CreateConversationDto,
) -> Result<i64, Box<dyn std::error::Error>> {
    let query = r#"
    INSERT INTO conversations
    (title, llm_model_id)
    VALUES(?, ?);
    "#;

    let CreateConversationDto {
        title,
        llm_model_id,
    } = create_conversation;

    match database_chida::connection::execute_command_with_params(db_pool, query, |qb| {
        qb.bind(title).bind(llm_model_id)
    })
    .await
    {
        Ok(result) if result.rows_affected() == 1 => Ok(result.last_insert_rowid()),
        Ok(result) => {
            log::warn!(
                "Insert de conversación afectó {} filas, se esperaba 1",
                result.rows_affected()
            );
            Ok(result.last_insert_rowid())
        }
        Err(e) => {
            log::error!("Error al establecer nuevo default: {}", e);
            Err(e)
        }
    }
}

pub async fn delete_by_id(
    db_pool: &DbPool,
    conversation_id: i64,
) -> Result<u64, Box<dyn std::error::Error>> {
    let query = r#"
    DELETE FROM conversations
    WHERE id = ?;
    "#;

    match database_chida::connection::execute_command_with_params(db_pool, query, |qb| {
        qb.bind(conversation_id)
    })
    .await
    {
        Ok(result) => Ok(result.rows_affected()),
        Err(e) => {
            log::error!("Error al eliminar conversación {}: {}", conversation_id, e);
            Err(e)
        }
    }
}

pub async fn get_messages_by_conversation_id(
    db_pool: &DbPool,
    conversation_id: i64,
) -> Result<Vec<MessageModel>, Box<dyn std::error::Error>> {
    let query = r#"
    SELECT id, conversation_id, role, content, created_at
    FROM messages
    WHERE conversation_id = ?
    ORDER BY created_at ASC;
    "#;

    let message_raw_results =
        database_chida::connection::execute_query_with_params(db_pool, query, |qb| {
            qb.bind(conversation_id)
        })
        .await;

    let message_rows = match message_raw_results {
        Ok(rows) => rows,
        Err(e) => {
            log::error!(
                "Error al obtener mensajes de la conversación {}: {}",
                conversation_id,
                e
            );
            return Err(e);
        }
    };

    let mut messages = Vec::new();

    for row in message_rows {
        let message = MessageModel {
            id: row.get("id"),
            conversation_id: row.get("conversation_id"),
            role: row.get("role"),
            content: row.get("content"),
            created_at: row.get("created_at"),
        };

        messages.push(message);
    }

    Ok(messages)
}

pub async fn add_message(
    db_pool: &DbPool,
    conversation_id: i64,
    role: &str,
    content: &str,
) -> Result<MessageModel, Box<dyn std::error::Error>> {
    let insert_query = r#"
    INSERT INTO messages
    (conversation_id, role, content)
    VALUES (?, ?, ?);
    "#;

    let insert_result =
        database_chida::connection::execute_command_with_params(db_pool, insert_query, |qb| {
            qb.bind(conversation_id).bind(role).bind(content)
        })
        .await;

    let insert_result = match insert_result {
        Ok(result) => result,
        Err(e) => {
            log::error!(
                "Error al insertar mensaje para la conversación {}: {}",
                conversation_id,
                e
            );
            return Err(e);
        }
    };

    let message_id = insert_result.last_insert_rowid();

    let fetch_query = r#"
    SELECT id, conversation_id, role, content, created_at
    FROM messages
    WHERE id = ?
    LIMIT 1;
    "#;

    let mut inserted_rows =
        match database_chida::connection::execute_query_with_params(db_pool, fetch_query, |qb| {
            qb.bind(message_id)
        })
        .await
        {
            Ok(rows) => rows,
            Err(e) => {
                log::error!(
                    "Error al recuperar el mensaje insertado {}: {}",
                    message_id,
                    e
                );
                return Err(e);
            }
        };

    if let Some(row) = inserted_rows.pop() {
        let message = MessageModel {
            id: row.get("id"),
            conversation_id: row.get("conversation_id"),
            role: row.get("role"),
            content: row.get("content"),
            created_at: row.get("created_at"),
        };

        Ok(message)
    } else {
        log::error!(
            "No se encontró el mensaje recién insertado con id {}",
            message_id
        );
        Err(Box::from("El mensaje insertado no pudo recuperarse"))
    }
}

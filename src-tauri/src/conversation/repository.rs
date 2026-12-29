use super::dto::ChatTurn;
use crate::{
    db::{
        connection::DbPool,
        models::{conversation::ConversationModel, message::MessageModel},
    },
    error::{AppError, Result},
};

pub async fn get_all(pool: &DbPool) -> Result<Vec<ConversationModel>> {
    Ok(sqlx::query_as(
        "SELECT id, title, llm_model_id, created_at FROM conversations ORDER BY id DESC",
    )
    .fetch_all(pool)
    .await?)
}

pub async fn create(pool: &DbPool, title: &str, model_id: i64) -> Result<ConversationModel> {
    sqlx::query_as(
        "INSERT INTO conversations (title, llm_model_id)
        SELECT ?, id FROM llm_models WHERE id = ?
        RETURNING id, title, llm_model_id, created_at",
    )
    .bind(title)
    .bind(model_id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::ModelMissing)
}

pub async fn delete_by_id(pool: &DbPool, id: i64) -> Result<u64> {
    Ok(sqlx::query("DELETE FROM conversations WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected())
}

pub async fn messages(pool: &DbPool, conversation_id: i64) -> Result<Vec<MessageModel>> {
    Ok(sqlx::query_as(
        "SELECT id, conversation_id, role, content, created_at FROM messages
        WHERE conversation_id = ? ORDER BY id",
    )
    .bind(conversation_id)
    .fetch_all(pool)
    .await?)
}

pub async fn completed_turn(
    pool: &DbPool,
    conversation_id: i64,
    request_id: &str,
) -> Result<Option<ChatTurn>> {
    let rows: Vec<MessageModel> = sqlx::query_as(
        "SELECT id, conversation_id, role, content, created_at
        FROM messages WHERE conversation_id = ? AND request_id = ? ORDER BY id",
    )
    .bind(conversation_id)
    .bind(request_id)
    .fetch_all(pool)
    .await?;
    let mut rows = rows.into_iter();
    match (rows.next(), rows.next()) {
        (None, None) => Ok(None),
        (Some(user), Some(assistant)) if user.role == "user" && assistant.role == "assistant" => {
            Ok(Some(ChatTurn { user, assistant }))
        }
        _ => Err(AppError::Database),
    }
}

// The first write checks the snapshot used for inference, including an empty history.
// A concurrent turn must not silently append a response built from stale context.
pub async fn save_turn(
    pool: &DbPool,
    conversation_id: i64,
    request_id: &str,
    last_id: Option<i64>,
    content: &str,
    reply: &str,
) -> Result<ChatTurn> {
    let mut tx = pool.begin().await?;
    let user = sqlx::query_as(
        "INSERT INTO messages (conversation_id, request_id, role, content)
        SELECT id, ?, 'user', ? FROM conversations WHERE id = ?
        AND (SELECT MAX(id) FROM messages WHERE conversation_id = ?) IS ?
        RETURNING id, conversation_id, role, content, created_at",
    )
    .bind(request_id)
    .bind(content)
    .bind(conversation_id)
    .bind(conversation_id)
    .bind(last_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AppError::Conflict)?;
    let assistant = sqlx::query_as(
        "INSERT INTO messages (conversation_id, request_id, role, content)
        VALUES (?, ?, 'assistant', ?) RETURNING id, conversation_id, role, content, created_at",
    )
    .bind(conversation_id)
    .bind(request_id)
    .bind(reply)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ChatTurn { user, assistant })
}

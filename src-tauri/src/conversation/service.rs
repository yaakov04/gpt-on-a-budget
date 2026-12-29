use super::{dto::ResponseConversationDto, repository};
use crate::{
    db::{
        connection::DbPool,
        models::{conversation::ConversationModel, message::MessageModel},
    },
    error::{AppError, Result},
    llm,
};

fn response(row: ConversationModel, messages: Vec<MessageModel>) -> ResponseConversationDto {
    ResponseConversationDto {
        id: row.id,
        title: row.title,
        llm_model_id: row.llm_model_id,
        created_at: row.created_at,
        messages,
    }
}

pub async fn get_all(pool: &DbPool) -> Result<Vec<ResponseConversationDto>> {
    let mut conversations = Vec::new();
    for row in repository::get_all(pool).await? {
        let messages = repository::messages(pool, row.id).await?;
        conversations.push(response(row, messages));
    }
    Ok(conversations)
}

pub async fn create(
    pool: &DbPool,
    title: String,
    model_id: Option<i64>,
) -> Result<ResponseConversationDto> {
    if title.trim().is_empty() {
        return Err(AppError::InvalidInput);
    }
    let id = match model_id {
        Some(id) => id,
        None => llm::service::get_default(pool).await?.id,
    };
    Ok(response(
        repository::create(pool, title.trim(), id).await?,
        vec![],
    ))
}

pub async fn delete_by_id(pool: &DbPool, id: i64) -> Result<i64> {
    match repository::delete_by_id(pool, id).await? {
        1 => Ok(id),
        _ => Err(AppError::ConversationMissing),
    }
}

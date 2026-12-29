use crate::{
    db::{connection::DbPool, models::llm::LlmModel},
    error::{AppError, Result},
};

pub async fn get_all(pool: &DbPool) -> Result<Vec<LlmModel>> {
    Ok(
        sqlx::query_as(
            "SELECT id, model_name, provider_id, is_default FROM llm_models ORDER BY id",
        )
        .fetch_all(pool)
        .await?,
    )
}

pub async fn get_default(pool: &DbPool) -> Result<LlmModel> {
    sqlx::query_as(
        "SELECT id, model_name, provider_id, is_default FROM llm_models WHERE is_default = 1",
    )
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::NoDefault)
}

pub async fn set_default(pool: &DbPool, id: i64) -> Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE llm_models SET is_default = 0 WHERE is_default = 1")
        .execute(&mut *tx)
        .await?;
    let result = sqlx::query("UPDATE llm_models SET is_default = 1 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() != 1 {
        tx.rollback().await?;
        return Err(AppError::ModelMissing);
    }
    tx.commit().await?;
    Ok(())
}

pub async fn conversation_model(pool: &DbPool, conversation_id: i64) -> Result<(String, String)> {
    sqlx::query_as(
        "SELECT p.provider_name, m.model_name FROM conversations c
        JOIN llm_models m ON m.id = c.llm_model_id
        JOIN llm_providers p ON p.id = m.provider_id WHERE c.id = ?",
    )
    .bind(conversation_id)
    .fetch_optional(pool)
    .await?
    .ok_or(AppError::ConversationMissing)
}

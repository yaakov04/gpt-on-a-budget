#[derive(sqlx::FromRow)]
pub struct ConversationModel {
    pub id: i64,
    pub title: String,
    pub llm_model_id: i64,
    pub created_at: String,
}

use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct LlmModel {
    pub id: i64,
    pub model_name: String,
    pub provider_id: i64,
    pub is_default: bool,
}

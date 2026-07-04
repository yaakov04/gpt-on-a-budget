use serde::Serialize;

#[derive(Serialize)]
pub struct LlmModel {
    pub id: i32,
    pub model_name: String,
    pub provider_id: i32,
    pub is_default: bool,
}

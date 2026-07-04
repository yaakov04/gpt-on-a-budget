use serde::Serialize;

#[derive(Serialize)]
pub struct MessageModel {
    pub id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub created_at: String,
}

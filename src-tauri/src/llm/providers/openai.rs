use super::{ChatMessage, ChatProvider};
use crate::{
    crypto_manager,
    error::{AppError, Result},
};
use async_trait::async_trait;
use reqwest::StatusCode;
use serde::Deserialize;
use std::time::Duration;

pub struct OpenAIProvider;

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Reply,
}

#[derive(Deserialize)]
struct Reply {
    content: String,
}

fn check_status(status: StatusCode) -> Result<()> {
    match status {
        s if s.is_success() => Ok(()),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(AppError::Unauthorized),
        StatusCode::TOO_MANY_REQUESTS => Err(AppError::RateLimited),
        s if s.is_server_error() => Err(AppError::Unavailable),
        _ => Err(AppError::Rejected),
    }
}

#[async_trait]
impl ChatProvider for OpenAIProvider {
    async fn chat(&self, model: &str, messages: &[ChatMessage]) -> Result<String> {
        let api_key = crypto_manager::read().await?;
        let response = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(120))
            .build()
            .map_err(|_| AppError::Unavailable)?
            .post("https://api.openai.com/v1/chat/completions")
            .bearer_auth(api_key)
            .json(&serde_json::json!({"model":model, "messages":messages}))
            .send()
            .await
            .map_err(|_| AppError::Unavailable)?;
        check_status(response.status())?;
        let completion: Completion = response
            .json()
            .await
            .map_err(|_| AppError::InvalidResponse)?;
        completion
            .choices
            .into_iter()
            .next()
            .map(|c| c.message.content)
            .filter(|text| !text.trim().is_empty())
            .ok_or(AppError::InvalidResponse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_only_depend_on_status() {
        assert_eq!(
            check_status(StatusCode::UNAUTHORIZED),
            Err(AppError::Unauthorized)
        );
        assert_eq!(
            check_status(StatusCode::TOO_MANY_REQUESTS),
            Err(AppError::RateLimited)
        );
        for code in 500..=599 {
            assert_eq!(
                check_status(StatusCode::from_u16(code).unwrap()),
                Err(AppError::Unavailable)
            );
        }
    }
}

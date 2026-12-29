use crate::error::{AppError, Result};
use keyring::Entry;

fn entry() -> Result<Entry> {
    Entry::new("gpt-on-a-budget", "openai_api_key").map_err(|_| AppError::Keyring)
}

fn optional<T>(result: keyring::Result<T>) -> Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(_) => Err(AppError::Keyring),
    }
}

async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|_| AppError::Keyring)?
}

pub async fn set(api_key: String) -> Result<()> {
    if api_key.trim().is_empty() {
        return Err(AppError::InvalidInput);
    }
    blocking(move || {
        entry()?
            .set_password(api_key.trim())
            .map_err(|_| AppError::Keyring)
    })
    .await
}

pub async fn read() -> Result<String> {
    blocking(|| {
        optional(entry()?.get_password())?
            .filter(|s| !s.trim().is_empty())
            .ok_or(AppError::NoKey)
    })
    .await
}

pub async fn has() -> Result<bool> {
    match read().await {
        Ok(_) => Ok(true),
        Err(AppError::NoKey) => Ok(false),
        Err(err) => Err(err),
    }
}

pub async fn delete() -> Result<()> {
    blocking(|| optional(entry()?.delete_password()).map(|_| ())).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_missing_entry_is_absence() {
        assert_eq!(optional::<()>(Err(keyring::Error::NoEntry)), Ok(None));
        let locked = keyring::Error::NoStorageAccess(
            std::io::Error::from(std::io::ErrorKind::PermissionDenied).into(),
        );
        assert_eq!(optional::<()>(Err(locked)), Err(AppError::Keyring));
    }
}

use thiserror::Error;

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, Error, PartialEq)]
pub enum AppError {
    #[error("No se pudo acceder a la base de datos.")]
    Database,
    #[error("La conversación no existe.")]
    ConversationMissing,
    #[error("El modelo solicitado no está disponible.")]
    ModelMissing,
    #[error("No hay un modelo predeterminado.")]
    NoDefault,
    #[error("La solicitud no es válida.")]
    InvalidInput,
    #[error(
        "La conversación cambió o el identificador de envío ya está en uso. Recarga el historial."
    )]
    Conflict,
    #[error("Ya hay una respuesta en curso en esta conversación.")]
    Busy,
    #[error("Configura una clave de API.")]
    NoKey,
    #[error("No se pudo acceder al llavero. Comprueba que esté desbloqueado.")]
    Keyring,
    #[error("El proveedor rechazó la credencial o el acceso al modelo.")]
    Unauthorized,
    #[error("Se alcanzó el límite de solicitudes o de cuota.")]
    RateLimited,
    #[error("El proveedor no está disponible temporalmente.")]
    Unavailable,
    #[error("El proveedor rechazó la solicitud.")]
    Rejected,
    #[error("El proveedor devolvió una respuesta inválida.")]
    InvalidResponse,
}

impl From<sqlx::Error> for AppError {
    fn from(_: sqlx::Error) -> Self {
        Self::Database
    }
}

// Only the fixed public message crosses the IPC boundary.
impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

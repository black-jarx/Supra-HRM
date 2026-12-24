use thiserror::Error;

/// Unified domain error type for Supra HRM.
#[derive(Debug, Error)]
pub enum SupraError {
    #[error("validation error on field '{field}': {message}")]
    Validation { field: String, message: String },

    #[error("permission denied: role '{role}' cannot perform '{action}'")]
    PermissionDenied { role: String, action: String },

    #[error("record not found: {entity} ({id})")]
    NotFound { entity: String, id: String },

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("arithmetic overflow in {0}")]
    Overflow(&'static str),

    #[error("database error: {0}")]
    Database(String),

    #[error("I/O error: {0}")]
    Io(String),

    #[error("serialization error: {0}")]
    Serialization(String),
}

pub type Result<T> = std::result::Result<T, SupraError>;

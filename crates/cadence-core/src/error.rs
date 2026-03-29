use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Invalid state: {0}")]
    InvalidState(String),

    #[error("Ambiguous ID: {0}")]
    AmbiguousId(String),

    #[error("{0}")]
    DeleteRequiresConfirm(String),

    #[error("Nothing to undo")]
    NothingToUndo,

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("{0}")]
    Internal(String),
}

impl AppError {
    pub fn error_code(&self) -> &'static str {
        match self {
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Validation(_) => "VALIDATION",
            AppError::InvalidState(_) => "ALREADY_COMPLETED",
            AppError::AmbiguousId(_) => "AMBIGUOUS_ID",
            AppError::DeleteRequiresConfirm(_) => "DELETE_REQUIRES_CONFIRM",
            AppError::NothingToUndo => "NOTHING_TO_UNDO",
            AppError::Database(_) => "DATABASE",
            AppError::Json(_) | AppError::Internal(_) => "INTERNAL",
        }
    }
}

pub type Result<T> = std::result::Result<T, AppError>;

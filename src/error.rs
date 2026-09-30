use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use thiserror::Error;

// This is specifically for runtime errors where clients should get an HTTP response.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error")]
    Database(#[from] sqlx::Error),

    #[error("hashing error")]
    HashError(String),

    // Internal error unrelated to actual user input
    // This is kept separate from actual validation errors to minimize attack surface
    #[error("Internal JsonWT error")]
    InternalJwtError(#[from] jsonwebtoken::errors::Error),

    #[error("User not found")]
    UserNotFoundError(String),

    #[error("System failure during validation")]
    SystemValidationError(String),

    #[error("Credentials did not pass")]
    ValidationError,

    // Exampls of below: a join error in tokio, a mutex error when locking
    // #[error("internal error out of our control")]
    // UndescribableError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        use AppError::*;
        let (status, client_msg) = match self {
            Database(err) => {
                tracing::error!(error = %err, "Database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            },
            HashError(err_msg) => {
                tracing::error!(error = %err_msg, "Hashing error");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            },
            // UndescribableError(err_msg) => {
            //     tracing::error!(error = %err_msg, "Undescribable error");
            //     (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            // },
            InternalJwtError(err) => {
                tracing::error!(error = %err, "jsonwebtoken internal error");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            },
            UserNotFoundError(err_msg) => { // Don't give specific error that user wasn't found or invalid
                tracing::error!(error = %err_msg, "User not found error");
                (StatusCode::UNAUTHORIZED, "Credentials validation error".to_string())
            },
            SystemValidationError(err_msg) => { // Don't give specific error that user wasn't found or invalid
                tracing::error!(error = %err_msg, "Error when processing credentials (not password failing verification)");
                (StatusCode::UNAUTHORIZED, "Credentials validation error".to_string())
            },
            ValidationError => { // Not a true error that needs to be tracked, nonetheless an error from the client side
                // tracing::error!(error = %err_msg, "Error when processing credentials (not password failing verification)");
                tracing::info!("Credentials did not pass");
                (StatusCode::UNAUTHORIZED, "Credentials validation error".to_string())
            },
        };

        (status, Json ( ErrorBody { error: client_msg } )).into_response()
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

pub type AppResult<T> = Result<T, AppError>;
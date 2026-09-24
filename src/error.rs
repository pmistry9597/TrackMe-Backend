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
        };

        (status, Json ( ErrorBody { error: client_msg } )).into_response()
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

pub type AppResult<T> = Result<T, AppError>;
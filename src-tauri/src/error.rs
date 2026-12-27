use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("invalid path: {0}")]
    InvalidPath(String),

    #[error("operation timed out")]
    Timeout,

    #[error("{0}")]
    Message(String),
}

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            code: &'a str,
            message: String,
        }

        let code = match self {
            AppError::Database(_) => "DATABASE",
            AppError::InvalidPath(_) => "INVALID_PATH",
            AppError::Timeout => "TIMEOUT",
            AppError::Message(_) => "MESSAGE",
        };
        Payload {
            code,
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

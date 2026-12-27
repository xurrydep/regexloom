use serde::Serialize;
use thiserror::Error;

use crate::core::regex_engine::EngineError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("{0}")]
    Engine(#[from] EngineError),
}

#[derive(Debug, Serialize)]
struct ErrorPayload<'a> {
    code: &'a str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    feature: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<usize>,
}

impl Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            AppError::Database(error) => ErrorPayload {
                code: "DATABASE",
                message: error.to_string(),
                feature: None,
                position: None,
            },
            AppError::Engine(error) => {
                let details = error.details();
                ErrorPayload {
                    code: details.code,
                    message: details.message,
                    feature: details.feature,
                    position: details.position,
                }
            }
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialises_engine_error_details() {
        let error = AppError::Engine(EngineError::UnsupportedSyntax {
            feature: "lookahead",
            engine: "rust-regex",
            position: 4,
        });
        let value = serde_json::to_value(&error).expect("serialize");
        assert_eq!(value["code"], "UNSUPPORTED_SYNTAX");
        assert_eq!(value["feature"], "lookahead");
        assert_eq!(value["position"], 4);
    }
}

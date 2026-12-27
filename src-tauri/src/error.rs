use serde::Serialize;
use thiserror::Error;

use crate::core::regex_engine::EngineError;
use crate::core::regex_parser::ParseError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("database lock poisoned")]
    Lock,

    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    Engine(#[from] EngineError),

    #[error("{0}")]
    Parse(#[from] ParseError),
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
            AppError::Io(error) => ErrorPayload {
                code: "IO",
                message: error.to_string(),
                feature: None,
                position: None,
            },
            AppError::Lock => ErrorPayload {
                code: "LOCK",
                message: self.to_string(),
                feature: None,
                position: None,
            },
            AppError::Validation(_) => ErrorPayload {
                code: "VALIDATION",
                message: self.to_string(),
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
            AppError::Parse(error) => {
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

    #[test]
    fn serialises_parse_error_position() {
        let error = AppError::Parse(ParseError::Syntax {
            position: 7,
            detail: "unclosed group".to_owned(),
        });
        let value = serde_json::to_value(&error).expect("serialize");
        assert_eq!(value["code"], "PARSE_ERROR");
        assert_eq!(value["position"], 7);
    }
}

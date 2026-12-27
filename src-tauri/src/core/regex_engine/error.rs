use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("pattern exceeds the {limit} byte limit ({actual} bytes)")]
    PatternTooLong { limit: usize, actual: usize },

    #[error("input exceeds the {limit} byte limit ({actual} bytes)")]
    InputTooLarge { limit: usize, actual: usize },

    #[error("flag '{flag}' is not supported by this engine")]
    InvalidFlag { flag: char },

    #[error("{feature} is not supported by {engine} (pattern byte {position})")]
    UnsupportedSyntax {
        feature: &'static str,
        engine: &'static str,
        position: usize,
    },

    #[error("invalid pattern: {detail}")]
    InvalidPattern { detail: String },

    #[error("operation exceeded the {limit} ms time limit")]
    Timeout { limit: u64 },
}

#[derive(Debug, Serialize)]
pub struct EngineErrorDetails {
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<usize>,
}

impl EngineError {
    pub fn details(&self) -> EngineErrorDetails {
        let (code, feature, position) = match self {
            EngineError::PatternTooLong { .. } => ("PATTERN_TOO_LONG", None, None),
            EngineError::InputTooLarge { .. } => ("INPUT_TOO_LARGE", None, None),
            EngineError::InvalidFlag { .. } => ("INVALID_FLAG", None, None),
            EngineError::UnsupportedSyntax {
                feature, position, ..
            } => ("UNSUPPORTED_SYNTAX", Some(*feature), Some(*position)),
            EngineError::InvalidPattern { .. } => ("INVALID_PATTERN", None, None),
            EngineError::Timeout { .. } => ("TIMEOUT", None, None),
        };
        EngineErrorDetails {
            code,
            message: self.to_string(),
            feature,
            position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_syntax_includes_feature_and_position() {
        let err = EngineError::UnsupportedSyntax {
            feature: "lookahead",
            engine: "rust-regex",
            position: 3,
        };
        let details = err.details();
        assert_eq!(details.code, "UNSUPPORTED_SYNTAX");
        assert_eq!(details.feature, Some("lookahead"));
        assert_eq!(details.position, Some(3));
    }

    #[test]
    fn other_errors_omit_optional_fields() {
        let details = EngineError::InvalidFlag { flag: 'z' }.details();
        assert_eq!(details.code, "INVALID_FLAG");
        assert!(details.feature.is_none());
        assert!(details.position.is_none());
    }
}

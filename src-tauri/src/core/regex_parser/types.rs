use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseRequest {
    pub pattern: String,
    #[serde(default)]
    pub flags: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseNode {
    pub id: usize,
    pub kind: &'static str,
    pub label: String,
    pub detail: String,
    pub start: usize,
    pub end: usize,
    pub children: Vec<ParseNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResult {
    pub engine: &'static str,
    pub pattern: String,
    pub flags: String,
    pub root: ParseNode,
    pub redos_safe: bool,
    pub node_count: usize,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("pattern exceeds the {limit} byte limit")]
    PatternTooLong { limit: usize },

    #[error("unsupported syntax: {feature} (pattern byte {position})")]
    UnsupportedSyntax {
        feature: &'static str,
        position: usize,
    },

    #[error("syntax error at pattern byte {position}: {detail}")]
    Syntax { position: usize, detail: String },
}

#[derive(Debug, Serialize)]
pub struct ParseErrorDetails {
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<usize>,
}

impl ParseError {
    pub fn details(&self) -> ParseErrorDetails {
        let (code, feature, position) = match self {
            ParseError::PatternTooLong { .. } => ("PATTERN_TOO_LONG", None, None),
            ParseError::UnsupportedSyntax {
                feature, position, ..
            } => ("UNSUPPORTED_SYNTAX", Some(*feature), Some(*position)),
            ParseError::Syntax { position, .. } => ("PARSE_ERROR", None, Some(*position)),
        };
        ParseErrorDetails {
            code,
            message: self.to_string(),
            feature,
            position,
        }
    }
}

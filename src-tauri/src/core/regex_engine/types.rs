use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegexTestRequest {
    pub pattern: String,
    #[serde(default)]
    pub flags: String,
    pub input: String,
    #[serde(default)]
    pub max_matches: Option<usize>,
}

/// Offsets are UTF-16 code units so they map directly onto JavaScript string indices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupCapture {
    pub index: usize,
    pub name: Option<String>,
    pub span: Option<Span>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchInfo {
    pub index: usize,
    pub span: Span,
    pub line: usize,
    pub column: usize,
    pub groups: Vec<GroupCapture>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegexTestResult {
    pub engine: &'static str,
    pub matches: Vec<MatchInfo>,
    pub match_count: usize,
    pub truncated: bool,
    pub elapsed_ms: u128,
    pub input_bytes: usize,
    pub input_chars: usize,
    pub line_count: usize,
}

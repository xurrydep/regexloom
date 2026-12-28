use serde::{Deserialize, Serialize};

use crate::error::AppError;

pub const MAX_LOG_BYTES: usize = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "debug"),
            LogLevel::Info => write!(f, "info"),
            LogLevel::Warning => write!(f, "warning"),
            LogLevel::Error => write!(f, "error"),
            LogLevel::Critical => write!(f, "critical"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
    pub source: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFileRequest {
    pub path: String,
    #[serde(default)]
    pub since: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFileResult {
    pub entries: Vec<LogEntry>,
    pub truncated: bool,
    pub total_lines: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFilterRequest {
    pub pattern: String,
    #[serde(default)]
    pub case_insensitive: bool,
    #[serde(default)]
    pub level_filter: Option<LogLevel>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogStats {
    pub total_entries: usize,
    pub by_level: Vec<(String, usize)>,
    pub earliest: Option<String>,
    pub latest: Option<String>,
}

fn is_level_include(entry: &LogEntry, level_filter: &Option<LogLevel>) -> bool {
    let rank = |level: LogLevel| match level {
        LogLevel::Debug => 0,
        LogLevel::Info => 1,
        LogLevel::Warning => 2,
        LogLevel::Error => 3,
        LogLevel::Critical => 4,
    };
    match level_filter {
        Some(min) => rank(entry.level) >= rank(*min),
        None => true,
    }
}

pub fn log_parse_file(request: &LogFileRequest) -> Result<LogFileResult, AppError> {
    let content = match std::fs::read_to_string(&request.path) {
        Ok(c) => c,
        Err(e) => {
            return Err(AppError::Validation(format!(
                "Failed to read log file: {}",
                e
            )))
        }
    };

    let total_lines = content.lines().count();
    let mut entries = Vec::new();
    let mut truncated = false;

    for line in content.lines().take(1000) {
        if entries.len() >= 1000 {
            truncated = true;
            break;
        }

        let entry: LogEntry = match serde_json::from_str(line) {
            Ok(e) => e,
            Err(_) => {
                // Try as plain text line
                entries.push(LogEntry {
                    timestamp: String::new(),
                    level: LogLevel::Info,
                    message: line.to_owned(),
                    source: None,
                    tags: Vec::new(),
                });
                continue;
            }
        };
        entries.push(entry);
    }

    Ok(LogFileResult {
        entries,
        truncated,
        total_lines,
    })
}

pub fn log_filter_entries(entries: &[LogEntry], request: &LogFilterRequest) -> Vec<LogEntry> {
    entries
        .iter()
        .filter(|entry| {
            // Level filter
            if let Some(level) = &request.level_filter {
                if !is_level_include(entry, level) {
                    return false;
                }
            }

            // Pattern filter
            let pattern = &request.pattern;
            let text_to_search = format!(
                "{} {}",
                entry.message,
                entry.source.as_deref().unwrap_or("")
            );
            if pattern.is_empty() {
                return true;
            }

            if request.case_insensitive {
                text_to_search
                    .to_lowercase()
                    .contains(&pattern.to_lowercase())
            } else {
                text_to_search.contains(pattern)
            }
        })
        .cloned()
        .collect()
}

pub fn log_stats(entries: &[LogEntry]) -> LogStats {
    let total = entries.len();
    let mut by_level: std::collections::HashMap<LogLevel, usize> = std::collections::HashMap::new();

    for entry in entries {
        *by_level.entry(entry.level.clone()).or_insert(0) += 1;
    }

    let by_level_sorted: Vec<(String, usize)> = by_level
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();

    let earliest = entries.iter().map(|e| &e.timestamp).min().cloned();

    let latest = entries.iter().map(|e| &e.timestamp).max().cloned();

    LogStats {
        total_entries: total,
        by_level: by_level_sorted,
        earliest,
        latest,
    }
}

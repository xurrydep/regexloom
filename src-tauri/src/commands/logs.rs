use tauri::command;

use crate::core::logs::{
    log_filter_entries, LogEntry, LogFileRequest, LogFileResult, LogFilterRequest, LogStats,
};
use crate::error::AppError;

#[command]
pub fn log_parse_file(request: LogFileRequest) -> Result<LogFileResult, AppError> {
    crate::core::logs::log_parse_file(&request)
}

#[command]
pub fn log_filter(entries: Vec<LogEntry>, request: LogFilterRequest) -> Vec<LogEntry> {
    log_filter_entries(&entries, &request)
}

#[command]
pub fn log_stats(entries: Vec<LogEntry>) -> LogStats {
    crate::core::logs::log_stats(&entries)
}

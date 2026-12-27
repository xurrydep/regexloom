use tauri::command;

use crate::core::regex_parser::{parse_pattern, ParseRequest, ParseResult};
use crate::error::AppError;

#[command]
pub fn regex_parse(request: ParseRequest) -> Result<ParseResult, AppError> {
    Ok(parse_pattern(&request)?)
}

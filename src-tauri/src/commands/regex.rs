use tauri::command;

use crate::core::regex_engine::{
    default_engine, EngineCapabilities, RegexTestRequest, RegexTestResult,
};
use crate::error::AppError;

#[command]
pub fn regex_capabilities() -> EngineCapabilities {
    default_engine().capabilities()
}

#[command]
pub fn regex_test(request: RegexTestRequest) -> Result<RegexTestResult, AppError> {
    Ok(default_engine().test(&request)?)
}

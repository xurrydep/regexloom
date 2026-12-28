use tauri::command;

use crate::core::diff::diff::{DiffRequest, DiffResult};
use crate::core::json::{
    JsonFormatRequest, JsonFormatResult, JsonMinifyRequest, JsonMinifyResult, JsonTreeRequest,
    JsonTreeResult, JsonToCsvRequest, JsonToCsvResult,
};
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

#[command]
pub fn text_diff(request: DiffRequest) -> Result<DiffResult, AppError> {
    crate::core::diff::diff::compare(&request)
}

#[command]
pub fn json_format(request: JsonFormatRequest) -> Result<JsonFormatResult, AppError> {
    crate::core::json::json_format(&request)
}

#[command]
pub fn json_minify(request: JsonMinifyRequest) -> Result<JsonMinifyResult, AppError> {
    crate::core::json::json_minify(&request)
}

#[command]
pub fn json_tree(request: JsonTreeRequest) -> Result<JsonTreeResult, AppError> {
    crate::core::json::json_tree(&request)
}

#[command]
pub fn json_to_csv(request: JsonToCsvRequest) -> Result<JsonToCsvResult, AppError> {
    crate::core::json::json_to_csv(&request)
}

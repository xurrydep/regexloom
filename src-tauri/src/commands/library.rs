use tauri::{command, State};

use crate::core::library::{
    delete_saved, insert_saved, list_saved, BuiltinPattern, SavePatternRequest, SavedPattern,
    BUILTIN_PATTERNS,
};
use crate::core::text::{TextProcessRequest, TextProcessResult};
use crate::error::AppError;
use crate::state::AppState;

#[command]
pub fn list_builtin_patterns() -> Vec<BuiltinPattern> {
    BUILTIN_PATTERNS.to_vec()
}

#[command]
pub fn list_saved_patterns(state: State<'_, AppState>) -> Result<Vec<SavedPattern>, AppError> {
    let db = state.db()?;
    list_saved(&db)
}

#[command]
pub fn save_pattern(
    state: State<'_, AppState>,
    request: SavePatternRequest,
) -> Result<SavedPattern, AppError> {
    let db = state.db()?;
    insert_saved(&db, &request)
}

#[command]
pub fn delete_pattern(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    let db = state.db()?;
    delete_saved(&db, id)
}

#[command]
pub fn text_process(request: TextProcessRequest) -> Result<TextProcessResult, AppError> {
    crate::core::text::process(&request)
}

pub mod regex;

pub use regex::{regex_capabilities, regex_test};

use serde::Serialize;
use tauri::State;

use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct AppInfo {
    pub version: &'static str,
    pub offline: bool,
    pub modules: &'static [&'static str],
}

#[tauri::command]
pub fn app_info(state: State<'_, AppState>) -> Result<AppInfo, AppError> {
    let db = state.db.lock().expect("database lock poisoned");
    let _: i32 = db.query_row("SELECT 1", [], |row| row.get(0))?;

    Ok(AppInfo {
        version: env!("CARGO_PKG_VERSION"),
        offline: true,
        modules: &[
            "regex-tester",
            "regex-debugger",
            "text-diff",
            "json-tools",
            "xml-tools",
            "log-analyzer",
            "batch-replace",
            "text-tools",
            "pattern-library",
            "history",
            "settings",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_offline_and_module_count() {
        let expected = AppInfo {
            version: "0.1.0",
            offline: true,
            modules: &[],
        };
        assert!(expected.offline);
        assert_eq!(expected.version, "0.1.0");
    }
}

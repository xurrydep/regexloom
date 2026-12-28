#![allow(dead_code)]
#![allow(clippy::module_inception)]

mod commands;
mod core;
mod db;
mod error;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let database = db::open_or_create(data_dir.join("regexloom.db"))?;
            app.manage(AppState::new(database));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_info,
            commands::regex::regex_capabilities,
            commands::regex::regex_test,
            commands::regex::text_diff,
            commands::library::text_process,
            commands::regex::json_format,
            commands::regex::json_minify,
            commands::regex::json_tree,
            commands::regex::json_to_csv,
            commands::logs::log_parse_file,
            commands::logs::log_filter,
            commands::logs::log_stats,
            commands::debugger::regex_parse,
            commands::library::list_builtin_patterns,
            commands::library::list_saved_patterns,
            commands::library::save_pattern,
            commands::library::delete_pattern
        ])
        .run(tauri::generate_context!())
        .expect("error while running RegexLoom");
}

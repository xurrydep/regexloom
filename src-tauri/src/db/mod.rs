use std::path::Path;

use rusqlite::Connection;

use crate::error::AppError;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS history_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL,
    title TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS saved_patterns (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    pattern TEXT NOT NULL,
    flags TEXT NOT NULL,
    sample_text TEXT NOT NULL DEFAULT '',
    engine TEXT NOT NULL DEFAULT 'rust-regex',
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS collections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS collection_patterns (
    collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
    pattern_id INTEGER NOT NULL REFERENCES saved_patterns(id) ON DELETE CASCADE,
    PRIMARY KEY (collection_id, pattern_id)
);

CREATE TABLE IF NOT EXISTS favorites (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    tool_key TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
);
"#;

pub fn init_schema(connection: &Connection) -> Result<(), AppError> {
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    connection.execute_batch(SCHEMA)?;
    Ok(())
}

pub fn open_or_create(path: impl AsRef<Path>) -> Result<Connection, AppError> {
    let connection = Connection::open(path)?;
    init_schema(&connection)?;
    Ok(connection)
}

#[cfg(test)]
pub fn open_in_memory() -> Result<Connection, AppError> {
    let connection = Connection::open_in_memory()?;
    init_schema(&connection)?;
    Ok(connection)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_creates_tables_and_allows_insert() {
        let db = open_in_memory().expect("init_db");
        db.execute(
            "INSERT INTO app_settings (key, value_json) VALUES (?1, ?2)",
            ("theme", "\"dark\""),
        )
        .expect("insert setting");
        let value: String = db
            .query_row(
                "SELECT value_json FROM app_settings WHERE key = ?1",
                ["theme"],
                |row| row.get(0),
            )
            .expect("query setting");
        assert_eq!(value, "\"dark\"");
    }
}

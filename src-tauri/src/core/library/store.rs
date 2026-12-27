use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::core::regex_engine::{default_engine, RegexTestRequest};
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedPattern {
    pub id: i64,
    pub name: String,
    pub category: String,
    pub pattern: String,
    pub flags: String,
    pub sample_text: String,
    pub engine: String,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavePatternRequest {
    pub name: String,
    #[serde(default)]
    pub category: String,
    pub pattern: String,
    #[serde(default)]
    pub flags: String,
    #[serde(default)]
    pub sample_text: String,
    #[serde(default)]
    pub description: String,
}

fn validate(request: &SavePatternRequest) -> Result<(), AppError> {
    if request.name.trim().is_empty() {
        return Err(AppError::Validation("Pattern name is required".to_owned()));
    }
    if request.pattern.trim().is_empty() {
        return Err(AppError::Validation("Pattern cannot be empty".to_owned()));
    }
    // Never persist a pattern the active engine cannot compile.
    default_engine().test(&RegexTestRequest {
        pattern: request.pattern.clone(),
        flags: request.flags.clone(),
        input: request.sample_text.clone(),
        max_matches: Some(1),
    })?;
    Ok(())
}

pub fn list_saved(connection: &Connection) -> Result<Vec<SavedPattern>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, category, pattern, flags, sample_text, engine, description, created_at, updated_at \
         FROM saved_patterns ORDER BY updated_at DESC, id DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(SavedPattern {
            id: row.get(0)?,
            name: row.get(1)?,
            category: row.get(2)?,
            pattern: row.get(3)?,
            flags: row.get(4)?,
            sample_text: row.get(5)?,
            engine: row.get(6)?,
            description: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
        })
    })?;
    let mut result = Vec::new();
    for row in rows {
        result.push(row?);
    }
    Ok(result)
}

pub fn insert_saved(
    connection: &Connection,
    request: &SavePatternRequest,
) -> Result<SavedPattern, AppError> {
    validate(request)?;
    let now = Utc::now().to_rfc3339();
    let engine = default_engine().capabilities().id.to_owned();
    connection.execute(
        "INSERT INTO saved_patterns \
         (name, category, pattern, flags, sample_text, engine, description, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            request.name.trim(),
            request.category.trim(),
            request.pattern,
            request.flags,
            request.sample_text,
            engine,
            request.description.trim(),
            now,
            now,
        ],
    )?;
    Ok(SavedPattern {
        id: connection.last_insert_rowid(),
        name: request.name.trim().to_owned(),
        category: request.category.trim().to_owned(),
        pattern: request.pattern.clone(),
        flags: request.flags.clone(),
        sample_text: request.sample_text.clone(),
        engine,
        description: request.description.trim().to_owned(),
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn delete_saved(connection: &Connection, id: i64) -> Result<(), AppError> {
    let removed = connection.execute("DELETE FROM saved_patterns WHERE id = ?1", [id])?;
    if removed == 0 {
        return Err(AppError::Validation(format!(
            "No saved pattern with id {id}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    fn sample_request() -> SavePatternRequest {
        SavePatternRequest {
            name: "Hex word".to_owned(),
            category: "Custom".to_owned(),
            pattern: r"\b[a-f0-9]{4}\b".to_owned(),
            flags: "i".to_owned(),
            sample_text: "dead beef".to_owned(),
            description: "Four hex characters".to_owned(),
        }
    }

    #[test]
    fn saves_lists_and_deletes_patterns() {
        let connection = db::open_in_memory().expect("db");
        let created = insert_saved(&connection, &sample_request()).expect("insert");
        assert_eq!(created.engine, "rust-regex");
        let listed = list_saved(&connection).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, created.id);
        delete_saved(&connection, created.id).expect("delete");
        assert!(list_saved(&connection).expect("list").is_empty());
    }

    #[test]
    fn rejects_invalid_patterns_and_names() {
        let connection = db::open_in_memory().expect("db");
        let mut request = sample_request();
        request.name = "  ".to_owned();
        assert!(matches!(
            insert_saved(&connection, &request),
            Err(AppError::Validation(_))
        ));

        let mut request = sample_request();
        request.pattern = "(?=bad)".to_owned();
        assert!(insert_saved(&connection, &request).is_err());
        assert!(list_saved(&connection).expect("list").is_empty());
    }
}

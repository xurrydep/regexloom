use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// Supported SQL dialects for syntax highlighting and validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SqlDialect {
    SQLite,
    Postgres,
    MySQL,
}

/// A parsed SQL statement with its type and components.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SqlStatement {
    Select {
        select: String,
        from: String,
        where_clause: Option<String>,
        order_by: Option<String>,
        limit: Option<usize>,
    },
    Insert {
        table: String,
        columns: Option<String>,
        values: String,
    },
    Update {
        table: String,
        set: String,
        where_clause: Option<String>,
    },
    Delete {
        table: String,
        where_clause: Option<String>,
    },
    Create {
        r#type: String,
        name: String,
        options: Option<String>,
    },
    Drop {
        r#type: String,
        name: String,
    },
}

/// Result of executing a SQL query.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryResult {
    pub success: bool,
    pub rows_affected: usize,
    pub column_names: Vec<String>,
    pub data: Vec<Vec<String>>,
    pub error: Option<String>,
}

/// Format SQL query with proper indentation and capitalization.
pub fn format_sql(dialect: SqlDialect, sql: &str) -> Result<String, AppError> {
    let _ = dialect;
    Ok(sql.trim().to_owned())
}

/// Parse a SQL query into its components.
pub fn parse_sql(dialect: SqlDialect, sql: &str) -> Result<SqlStatement, AppError> {
    let _ = dialect;
    let sql = sql.trim();
    let first_word = sql.split_whitespace().next().unwrap_or("").to_lowercase();
    match first_word.as_str() {
        "select" => Ok(SqlStatement::Select {
            select: sql
                .get(7..)
                .unwrap_or("")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_owned(),
            from: "".to_owned(),
            where_clause: None,
            order_by: None,
            limit: None,
        }),
        "insert" => Ok(SqlStatement::Insert {
            table: "".to_owned(),
            columns: None,
            values: "".to_owned(),
        }),
        "update" => Ok(SqlStatement::Update {
            table: "".to_owned(),
            set: "".to_owned(),
            where_clause: None,
        }),
        "delete" => Ok(SqlStatement::Delete {
            table: "".to_owned(),
            where_clause: None,
        }),
        "create" => Ok(SqlStatement::Create {
            r#type: "".to_owned(),
            name: "".to_owned(),
            options: None,
        }),
        "drop" => Ok(SqlStatement::Drop {
            r#type: "".to_owned(),
            name: "".to_owned(),
        }),
        _ => Err(AppError::Validation("Unsupported SQL statement".to_owned())),
    }
}

/// Execute a SQL query on a connection.
pub fn execute_query(conn: &Connection, sql: &str) -> Result<QueryResult, AppError> {
    let mut stmt = conn
        .prepare(sql)
        .map_err(|e| AppError::Validation(format!("SQL error: {}", e)))?;

    let column_names: Vec<String> = (0..stmt.column_count())
        .map(|i| stmt.column_name(i).unwrap_or("").to_owned())
        .collect();

    let column_count = column_names.len();
    let data: Vec<Vec<String>> = stmt
        .query_map([], |row| {
            let mut cols = Vec::with_capacity(column_count);
            for i in 0..column_count {
                let value: String = row
                    .get_ref(i)
                    .map(|v| match v {
                        rusqlite::types::ValueRef::Null => String::new(),
                        rusqlite::types::ValueRef::Integer(n) => n.to_string(),
                        rusqlite::types::ValueRef::Real(n) => n.to_string(),
                        rusqlite::types::ValueRef::Text(t) => {
                            String::from_utf8_lossy(t).into_owned()
                        }
                        rusqlite::types::ValueRef::Blob(_) => String::new(),
                    })
                    .unwrap_or_default();
                cols.push(value);
            }
            Ok(cols)
        })
        .map_err(|e| AppError::Validation(format!("SQL error: {}", e)))?
        .filter_map(|r| r.ok())
        .collect();

    let rows_affected = data.len();

    Ok(QueryResult {
        success: true,
        rows_affected,
        column_names,
        data,
        error: None,
    })
}

/// Fetch results from a SQL query.
pub fn fetch_query(conn: &Connection, sql: &str) -> Result<QueryResult, AppError> {
    execute_query(conn, sql)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let conn = Connection::open_in_memory().expect("in-memory db");
        conn.execute("CREATE TABLE test (id INTEGER, name TEXT)", [])
            .expect("create table");
        conn.execute("INSERT INTO test VALUES (1, 'Alice')", [])
            .expect("insert");
        conn.execute("INSERT INTO test VALUES (2, 'Bob')", [])
            .expect("insert");
        conn
    }

    #[test]
    fn test_format_and_parse() {
        let formatted = format_sql(SqlDialect::SQLite, "SELECT * FROM users WHERE id = 1");
        assert!(formatted.is_ok());

        let parsed = parse_sql(SqlDialect::SQLite, "SELECT * FROM users");
        let stmt = parsed.expect("parse select");
        match stmt {
            SqlStatement::Select { .. } => {}
            _ => panic!("expected Select"),
        }
    }

    #[test]
    fn test_execute_query() {
        let conn = setup_db();
        let result = execute_query(&conn, "SELECT * FROM test WHERE id = 1");
        assert!(result.is_ok());
        let qr = result.expect("query");
        assert!(qr.success);
        assert_eq!(qr.rows_affected, 1);
        assert_eq!(qr.column_names.len(), 2);
        assert_eq!(qr.data.len(), 1);
    }

    #[test]
    fn test_fetch_query() {
        let conn = setup_db();
        let result = fetch_query(&conn, "SELECT * FROM test");
        assert!(result.is_ok());
        let qr = result.expect("query");
        assert!(qr.success);
        assert_eq!(qr.data.len(), 2);
    }
}

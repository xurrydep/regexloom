use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::AppError;

pub const MAX_JSON_BYTES: usize = 5_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsonGranularity {
    Flat,
    Tree,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonFormatRequest {
    pub input: String,
    #[serde(default)]
    pub compact: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonFormatResult {
    pub output: String,
    pub is_valid: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonMinifyRequest {
    pub input: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonMinifyResult {
    pub output: String,
    pub chars_saved: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonTreeRequest {
    pub input: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonTreeNode {
    pub key: String,
    pub value: String,
    pub children: Vec<JsonTreeNode>,
    pub path: String,
    pub depth: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonTreeResult {
    pub root: JsonTreeNode,
    pub total_nodes: usize,
    pub max_depth: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonPathRequest {
    pub input: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonPathResult {
    pub values: Vec<Value>,
    pub found: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonToCsvRequest {
    pub input: String,
    #[serde(default)]
    pub sep: char,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonToCsvResult {
    pub output: String,
    pub rows: usize,
    pub cols: usize,
}

pub fn json_format(request: &JsonFormatRequest) -> Result<JsonFormatResult, AppError> {
    let parsed: Value = match serde_json::from_str(&request.input) {
        Ok(v) => v,
        Err(e) => {
            return Ok(JsonFormatResult {
                output: request.input.clone(),
                is_valid: false,
                error: Some(e.to_string()),
            })
        }
    };

    let output = if request.compact {
        serde_json::to_string(&parsed).unwrap_or_else(|_| request.input.clone())
    } else {
        serde_json::to_string_pretty(&parsed).unwrap_or_else(|_| request.input.clone())
    };

    Ok(JsonFormatResult {
        output,
        is_valid: true,
        error: None,
    })
}

pub fn json_minify(request: &JsonMinifyRequest) -> Result<JsonMinifyResult, AppError> {
    let parsed: Value = match serde_json::from_str(&request.input) {
        Ok(v) => v,
        Err(e) => return Err(AppError::Validation(format!("Invalid JSON: {}", e))),
    };

    let output = serde_json::to_string(&parsed).map_err(|e| AppError::Validation(e.to_string()))?;
    let original_size = request.input.len();
    let new_size = output.len();
    let chars_saved = original_size.saturating_sub(new_size);

    Ok(JsonMinifyResult {
        output,
        chars_saved,
    })
}

pub fn json_tree(request: &JsonTreeRequest) -> Result<JsonTreeResult, AppError> {
    let parsed: Value = match serde_json::from_str(&request.input) {
        Ok(v) => v,
        Err(e) => return Err(AppError::Validation(format!("Invalid JSON: {}", e))),
    };

    let (root, total_nodes, max_depth) = build_value(&parsed, "");

    Ok(JsonTreeResult {
        root,
        total_nodes,
        max_depth,
    })
}

fn build_value(value: &Value, path: &str) -> (JsonTreeNode, usize, usize) {
    let depth = path.split('.').filter(|s| !s.is_empty()).count();
    let key = if path.is_empty() {
        "root".to_owned()
    } else {
        path.to_owned()
    };

    match value {
        Value::Null => {
            let node = JsonTreeNode {
                key: key.clone(),
                value: "null".to_owned(),
                children: Vec::new(),
                path: path.to_owned(),
                depth,
            };
            return (node, 1, depth);
        }
        Value::Bool(b) => {
            let node = JsonTreeNode {
                key: key.clone(),
                value: b.to_string(),
                children: Vec::new(),
                path: path.to_owned(),
                depth,
            };
            return (node, 1, depth);
        }
        Value::Number(n) => {
            let node = JsonTreeNode {
                key: key.clone(),
                value: n.to_string(),
                children: Vec::new(),
                path: path.to_owned(),
                depth,
            };
            return (node, 1, depth);
        }
        Value::String(s) => {
            let node = JsonTreeNode {
                key: key.clone(),
                value: s.clone(),
                children: Vec::new(),
                path: path.to_owned(),
                depth,
            };
            return (node, 1, depth);
        }
        Value::Array(arr) => {
            let mut children = Vec::new();
            let mut total = 1; // count the array itself
            let mut max_d = depth;

            for (i, item) in arr.iter().enumerate() {
                let item_path = if path.is_empty() {
                    format!("[{}]", i)
                } else {
                    format!("[{}]{}", i, path)
                };
                let (child, c_total, c_max) = build_value(item, &item_path);
                children.push(child);
                total += c_total;
                max_d = max_d.max(c_max);
            }

            let node = JsonTreeNode {
                key,
                value: format!("[] ({})", arr.len()),
                children,
                path: path.to_owned(),
                depth,
            };
            return (node, total, max_d);
        }
        Value::Object(obj) => {
            let mut children = Vec::new();
            let mut total = 1; // count the object itself
            let mut max_d = depth;

            let mut keys: Vec<&String> = obj.keys().collect();
            keys.sort(); // sort for consistent ordering

            for key in keys {
                let value = &obj[key];
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", path, key)
                };
                let (child, c_total, c_max) = build_value(value, &child_path);
                children.push(child);
                total += c_total;
                max_d = max_d.max(c_max);
            }

            let node = JsonTreeNode {
                key,
                value: obj.keys().len().to_string(),
                children,
                path: path.to_owned(),
                depth,
            };
            return (node, total, max_d);
        }
    }
}

pub fn json_to_csv(request: &JsonToCsvRequest) -> Result<JsonToCsvResult, AppError> {
    let parsed: Value = match serde_json::from_str(&request.input) {
        Ok(v) => v,
        Err(e) => return Err(AppError::Validation(format!("Invalid JSON: {}", e))),
    };

    let rows = extract_rows_for_csv(&parsed);
    let mut output = String::new();

    if rows.is_empty() {
        return Ok(JsonToCsvResult {
            output: String::new(),
            rows: 0,
            cols: 0,
        });
    }

    let mut headers: Vec<String> = rows
        .iter()
        .flat_map(|row| row.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    if headers.is_empty() {
        headers.push("value".to_owned());
    }
    output.push_str(&headers.join(&request.sep.to_string()));
    output.push('\n');

    for row in &rows {
        let values: Vec<String> = headers
            .iter()
            .map(|key| match row.get(key) {
                Some(Value::String(text)) => format!("\"{}\"", text.replace('"', "\"\"")),
                Some(value) => value.to_string(),
                None => String::new(),
            })
            .collect();
        output.push_str(&values.join(&request.sep.to_string()));
        output.push('\n');
    }

    Ok(JsonToCsvResult {
        output,
        rows: rows.len(),
        cols: headers.len(),
    })
}

fn extract_rows_for_csv(value: &Value) -> Vec<serde_json::Map<String, Value>> {
    let mut rows = Vec::new();
    extract_rows_recursive(value, &mut rows);
    rows
}

fn extract_rows_recursive(value: &Value, rows: &mut Vec<serde_json::Map<String, Value>>) {
    match value {
        Value::Object(obj) => {
            rows.push(obj.clone());
            for item in obj.values() {
                extract_rows_recursive(item, rows);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                extract_rows_recursive(item, rows);
            }
        }
        Value::Null => rows.push(serde_json::Map::new()),
        leaf => {
            let mut row = serde_json::Map::new();
            row.insert("value".to_owned(), leaf.clone());
            rows.push(row);
        }
    }
}

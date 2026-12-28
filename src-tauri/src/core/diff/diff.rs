use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};

use crate::error::AppError;

/// Hard per-side cap to keep WebView memory and diff time bounded.
pub const MAX_DIFF_BYTES: usize = 2_000_000;
const MAX_DIFF_ROWS: usize = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DiffGranularity {
    #[default]
    Line,
    Word,
    Char,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffRequest {
    pub left: String,
    pub right: String,
    #[serde(default)]
    pub granularity: DiffGranularity,
    #[serde(default)]
    pub ignore_whitespace: bool,
    #[serde(default)]
    pub ignore_case: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DiffRowKind {
    Equal,
    Insert,
    Delete,
    Replace,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffRow {
    pub kind: DiffRowKind,
    pub left_line: Option<usize>,
    pub right_line: Option<usize>,
    pub left_text: String,
    pub right_text: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffResult {
    pub rows: Vec<DiffRow>,
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
    pub truncated: bool,
    /// Line-based unified diff, exported independently of comparison granularity.
    pub unified: String,
}

fn tokenize(input: &str, granularity: DiffGranularity) -> Vec<String> {
    match granularity {
        DiffGranularity::Line => input.lines().map(str::to_owned).collect(),
        DiffGranularity::Word => input
            .split_inclusive(char::is_whitespace)
            .map(str::to_owned)
            .collect(),
        DiffGranularity::Char => input.chars().map(|ch| ch.to_string()).collect(),
    }
}

fn normalize(token: &str, ignore_whitespace: bool, ignore_case: bool) -> String {
    let cleaned = if ignore_whitespace {
        token.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        token.to_owned()
    };
    if ignore_case {
        cleaned.to_lowercase()
    } else {
        cleaned
    }
}

fn pair_rows(
    left_tokens: &[String],
    right_tokens: &[String],
    tags: &[(ChangeTag, Option<usize>, Option<usize>)],
) -> (Vec<DiffRow>, usize, usize, usize, bool) {
    let mut rows = Vec::new();
    let mut added = 0;
    let mut removed = 0;
    let mut unchanged = 0;
    let mut pending_delete: Option<DiffRow> = None;

    for &(tag, old_index, new_index) in tags {
        match tag {
            ChangeTag::Equal => {
                if let Some(deleted) = pending_delete.take() {
                    rows.push(deleted);
                    removed += 1;
                }
                rows.push(DiffRow {
                    kind: DiffRowKind::Equal,
                    left_line: old_index.map(|i| i + 1),
                    right_line: new_index.map(|i| i + 1),
                    left_text: old_index
                        .map(|i| left_tokens[i].clone())
                        .unwrap_or_default(),
                    right_text: new_index
                        .map(|i| right_tokens[i].clone())
                        .unwrap_or_default(),
                });
                unchanged += 1;
            }
            ChangeTag::Delete => {
                if let Some(deleted) = pending_delete.take() {
                    rows.push(deleted);
                    removed += 1;
                }
                let text = old_index
                    .map(|i| left_tokens[i].clone())
                    .unwrap_or_default();
                pending_delete = Some(DiffRow {
                    kind: DiffRowKind::Delete,
                    left_line: old_index.map(|i| i + 1),
                    right_line: None,
                    left_text: text,
                    right_text: String::new(),
                });
            }
            ChangeTag::Insert => {
                let inserted = DiffRow {
                    kind: DiffRowKind::Insert,
                    left_line: None,
                    right_line: new_index.map(|i| i + 1),
                    left_text: String::new(),
                    right_text: new_index
                        .map(|i| right_tokens[i].clone())
                        .unwrap_or_default(),
                };
                if let Some(mut deleted) = pending_delete.take() {
                    removed += 1;
                    deleted.kind = DiffRowKind::Replace;
                    deleted.right_line = inserted.right_line;
                    deleted.right_text = inserted.right_text;
                    rows.push(deleted);
                } else {
                    rows.push(inserted);
                }
                added += 1;
            }
        }
        if rows.len() >= MAX_DIFF_ROWS {
            return (rows, added, removed, unchanged, true);
        }
    }
    if let Some(deleted) = pending_delete {
        rows.push(deleted);
        removed += 1;
    }
    let truncated = rows.len() >= MAX_DIFF_ROWS;
    (rows, added, removed, unchanged, truncated)
}

pub fn compare(request: &DiffRequest) -> Result<DiffResult, AppError> {
    if request.left.len() > MAX_DIFF_BYTES || request.right.len() > MAX_DIFF_BYTES {
        return Err(AppError::Validation(format!(
            "Each side must be at most {MAX_DIFF_BYTES} bytes"
        )));
    }

    let left_tokens = tokenize(&request.left, request.granularity);
    let right_tokens = tokenize(&request.right, request.granularity);
    let left_norm: Vec<String> = left_tokens
        .iter()
        .map(|token| normalize(token, request.ignore_whitespace, request.ignore_case))
        .collect();
    let right_norm: Vec<String> = right_tokens
        .iter()
        .map(|token| normalize(token, request.ignore_whitespace, request.ignore_case))
        .collect();

    let left_refs: Vec<&str> = left_norm.iter().map(String::as_str).collect();
    let right_refs: Vec<&str> = right_norm.iter().map(String::as_str).collect();
    let diff = TextDiff::from_slices(&left_refs, &right_refs);
    let tags: Vec<(ChangeTag, Option<usize>, Option<usize>)> = diff
        .iter_all_changes()
        .map(|change| (change.tag(), change.old_index(), change.new_index()))
        .collect();
    let (rows, added, removed, unchanged, truncated) =
        pair_rows(&left_tokens, &right_tokens, &tags);

    let unified = TextDiff::from_lines(&request.left, &request.right)
        .unified_diff()
        .header("left", "right")
        .to_string();

    Ok(DiffResult {
        rows,
        added,
        removed,
        unchanged,
        truncated,
        unified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(left: &str, right: &str) -> DiffRequest {
        DiffRequest {
            left: left.to_owned(),
            right: right.to_owned(),
            granularity: DiffGranularity::Line,
            ignore_whitespace: false,
            ignore_case: false,
        }
    }

    #[test]
    fn detects_added_removed_and_replaced_lines() {
        let result = compare(&request(
            "alpha\nbeta\nold\ngamma",
            "alpha\nnew\ngamma\nextra",
        ))
        .expect("diff");
        assert_eq!(result.added, 2);
        assert_eq!(result.removed, 2);
        assert!(result
            .rows
            .iter()
            .any(|row| row.kind == DiffRowKind::Replace));
        assert!(result.unified.contains("--- left"));
        assert!(result.unified.contains("+++ right"));
        assert!(result.unified.contains("+extra"));
    }

    #[test]
    fn normalises_whitespace_and_case_when_requested() {
        let mut req = request("Hello  world\nfoo", "hello world\nFOO");
        req.ignore_whitespace = true;
        req.ignore_case = true;
        let result = compare(&req).expect("diff");
        assert_eq!(result.added, 0);
        assert_eq!(result.removed, 0);
        assert_eq!(result.unchanged, 2);
    }

    #[test]
    fn supports_word_and_char_granularity() {
        let mut words = request("one two", "one three");
        words.granularity = DiffGranularity::Word;
        let word_result = compare(&words).expect("word diff");
        assert!(word_result
            .rows
            .iter()
            .any(|row| row.kind == DiffRowKind::Replace));

        let mut chars = request("cat", "cart");
        chars.granularity = DiffGranularity::Char;
        let char_result = compare(&chars).expect("char diff");
        assert_eq!(char_result.added, 1);
        assert_eq!(char_result.removed, 0);
    }

    #[test]
    fn rejects_inputs_over_cap() {
        let req = request(&"a".repeat(MAX_DIFF_BYTES + 1), "a");
        assert!(matches!(compare(&req), Err(AppError::Validation(_))));
    }
}

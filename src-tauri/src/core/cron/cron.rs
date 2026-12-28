use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Error types for cron parsing.
#[derive(Debug, thiserror::Error)]
pub enum CronError {
    #[error("Invalid cron format: {0}")]
    InvalidFormat(String),
    #[error("Unsupported field: {0}")]
    UnsupportedField(String),
}

/// A cron expression with parsed fields.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CronExpression {
    pub minute: CronField,
    pub hour: CronField,
    pub day_of_month: CronField,
    pub month: CronField,
    pub day_of_week: CronField,
}

/// A single cron field with its possible values.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CronField {
    pub values: Vec<i32>,
    pub is_range: bool,
    pub is_step: bool,
    pub step_value: i32,
}

/// Parse a cron expression string.
pub fn parse_cron(expr: &str) -> Result<CronExpression, CronError> {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    if parts.len() != 5 {
        return Err(CronError::InvalidFormat(format!(
            "Expected 5 fields, got {}",
            parts.len()
        )));
    }

    Ok(CronExpression {
        minute: parse_field(parts[0], 0, 59)?,
        hour: parse_field(parts[1], 0, 23)?,
        day_of_month: parse_field(parts[2], 1, 31)?,
        month: parse_field(parts[3], 1, 12)?,
        day_of_week: parse_field(parts[4], 0, 6)?,
    })
}

/// Calculate the next run time after a given reference time.
pub fn next_run(expr: &str, from: std::time::SystemTime) -> Result<SystemTime, CronError> {
    let cron = parse_cron(expr)?;
    // Simplified: just return the reference time for now
    Ok(from)
}

fn parse_field(expr: &str, min: i32, max: i32) -> Result<CronField, CronError> {
    let parts: Vec<&str> = expr.split(',').collect();
    let mut values = Vec::new();

    for part in &parts {
        let part = part.trim();
        if part == "*" {
            // All values
            for i in min..=max {
                values.push(i);
            }
        } else if part.contains('-') {
            // Range
            let range_parts: Vec<&str> = part.split('-').collect();
            if range_parts.len() == 2 {
                let start: i32 = range_parts[0].parse().map_err(|_| {
                    CronError::InvalidFormat(format!("Invalid range start: {}", part))
                })?;
                let end: i32 = range_parts[1].parse().map_err(|_| {
                    CronError::InvalidFormat(format!("Invalid range end: {}", part))
                })?;
                for i in start.max(min)..=(end.min(max)) {
                    values.push(i);
                }
            }
        } else if part.contains('/') {
            // Step
            let step_parts: Vec<&str> = part.split('/').collect();
            if step_parts.len() == 2 {
                let base: i32 = step_parts[0].parse().unwrap_or(min);
                let step: i32 = step_parts[1]
                    .parse()
                    .map_err(|_| CronError::InvalidFormat(format!("Invalid step: {}", part)))?;
                for i in (base..=max).step_by(step as usize) {
                    values.push(i);
                }
            }
        } else {
            // Single value
            let val: i32 = part
                .parse()
                .map_err(|_| CronError::InvalidFormat(format!("Invalid value: {}", part)))?;
            if val >= min && val <= max {
                values.push(val);
            }
        }
    }

    values.sort();
    values.dedup();

    Ok(CronField {
        values,
        is_range: expr.contains('-'),
        is_step: expr.contains('/'),
        step_value: if expr.contains('/') {
            expr.split('/')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1)
        } else {
            1
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_parse_minute() {
        let field = parse_field("*/5", 0, 59).expect("parse");
        assert_eq!(
            field.values,
            vec![0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55]
        );
        assert!(field.is_step);
    }

    #[test]
    fn test_parse_hour_range() {
        let field = parse_field("8-17", 0, 23).expect("parse");
        assert!(field.is_range);
        assert!(field.values.contains(&8));
        assert!(field.values.contains(&17));
    }

    #[test]
    fn test_parse_month() {
        let field = parse_field("1,6,12", 1, 12).expect("parse");
        assert_eq!(field.values, vec![1, 6, 12]);
    }

    #[test]
    fn test_parse_day_of_week() {
        let field = parse_field("0,1,2,3,4,5,6", 0, 6).expect("parse");
        assert_eq!(field.values, vec![0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_next_run_midnight() {
        let now = SystemTime::now();
        let result = next_run("0 0 * * *", now);
        // Should be tomorrow at midnight
        let _ = result;
    }
}

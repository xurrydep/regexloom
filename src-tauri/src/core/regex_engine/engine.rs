use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

use regex::{CaptureLocations, Regex, RegexBuilder};

use super::capabilities::{EngineCapabilities, DEFAULT_MAX_MATCHES, HARD_MAX_MATCHES};
use super::error::EngineError;
use super::offsets::{count_lines, OffsetMapper, Position};
use super::syntax::find_unsupported;
use super::types::{GroupCapture, MatchInfo, RegexTestRequest, RegexTestResult, Span};

pub trait RegexEngine: Send + Sync {
    fn capabilities(&self) -> EngineCapabilities;
    fn test(&self, request: &RegexTestRequest) -> Result<RegexTestResult, EngineError>;
}

pub struct RustRegexEngine;

impl RustRegexEngine {
    fn compile(&self, request: &RegexTestRequest) -> Result<Regex, EngineError> {
        let caps = self.capabilities();
        let pattern_len = request.pattern.len();
        if pattern_len > caps.max_pattern_len {
            return Err(EngineError::PatternTooLong {
                limit: caps.max_pattern_len,
                actual: pattern_len,
            });
        }
        let input_len = request.input.len();
        if input_len > caps.max_input_bytes {
            return Err(EngineError::InputTooLarge {
                limit: caps.max_input_bytes,
                actual: input_len,
            });
        }

        let mut builder = RegexBuilder::new(&request.pattern);
        builder.unicode(caps.unicode);
        for flag in request.flags.chars() {
            if !caps.supported_flags.contains(&flag.to_string().as_str()) {
                return Err(EngineError::InvalidFlag { flag });
            }
            match flag {
                'i' => {
                    builder.case_insensitive(true);
                }
                'm' => {
                    builder.multi_line(true);
                }
                's' => {
                    builder.dot_matches_new_line(true);
                }
                'x' => {
                    builder.ignore_whitespace(true);
                }
                _ => return Err(EngineError::InvalidFlag { flag }),
            }
        }

        builder.build().map_err(|error| {
            if let Some(unsupported) = find_unsupported(&request.pattern) {
                EngineError::UnsupportedSyntax {
                    feature: unsupported.feature,
                    engine: caps.id,
                    position: unsupported.position,
                }
            } else {
                EngineError::InvalidPattern {
                    detail: error.to_string(),
                }
            }
        })
    }
}

impl RegexEngine for RustRegexEngine {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities::rust_regex()
    }

    fn test(&self, request: &RegexTestRequest) -> Result<RegexTestResult, EngineError> {
        let caps = self.capabilities();
        let started = Instant::now();
        let regex = self.compile(request)?;
        let input = request.input.as_str();
        let limit = request
            .max_matches
            .unwrap_or(DEFAULT_MAX_MATCHES)
            .clamp(1, HARD_MAX_MATCHES);

        let capture_names: Vec<Option<&str>> = regex.capture_names().collect();
        let group_count = capture_names.len().saturating_sub(1);

        let mut mapper = OffsetMapper::new(input);
        let mut locations = CaptureLocations::new(&regex);
        let mut matches = Vec::new();
        let mut truncated = false;

        for found in regex.find_iter(input).take(limit + 1) {
            if started.elapsed().as_millis() >= u128::from(caps.timeout_ms) {
                return Err(EngineError::Timeout {
                    limit: caps.timeout_ms,
                });
            }
            if matches.len() == limit {
                truncated = true;
                break;
            }

            regex
                .captures_read_at(&mut locations, input, found.start())
                .expect("match yielded by find_iter always has capture locations");

            let mut byte_offsets = BTreeSet::new();
            byte_offsets.insert(found.start());
            byte_offsets.insert(found.end());
            for index in 1..=group_count {
                if let Some(group) = locations.get(index) {
                    byte_offsets.insert(group.0);
                    byte_offsets.insert(group.1);
                }
            }

            let mut positions: HashMap<usize, Position> = HashMap::new();
            for byte_offset in byte_offsets {
                if let Some(position) = mapper.position_at(byte_offset) {
                    positions.insert(byte_offset, position);
                }
            }

            let start = positions[&found.start()];
            let end = positions[&found.end()];
            let mut groups = Vec::with_capacity(group_count);
            for index in 1..=group_count {
                let span = locations.get(index).and_then(|(group_start, group_end)| {
                    let start_pos = positions.get(&group_start)?;
                    let end_pos = positions.get(&group_end)?;
                    Some(Span {
                        start: start_pos.utf16_offset,
                        end: end_pos.utf16_offset,
                        text: input[group_start..group_end].to_owned(),
                    })
                });
                groups.push(GroupCapture {
                    index,
                    name: capture_names
                        .get(index)
                        .copied()
                        .flatten()
                        .map(str::to_owned),
                    span,
                });
            }

            matches.push(MatchInfo {
                index: matches.len(),
                span: Span {
                    start: start.utf16_offset,
                    end: end.utf16_offset,
                    text: found.as_str().to_owned(),
                },
                line: start.line,
                column: start.column,
                groups,
            });
        }

        Ok(RegexTestResult {
            engine: caps.id,
            matches,
            match_count: matches.len(),
            truncated,
            elapsed_ms: started.elapsed().as_millis(),
            input_bytes: input.len(),
            input_chars: input.chars().count(),
            line_count: count_lines(input),
        })
    }
}

pub fn default_engine() -> &'static dyn RegexEngine {
    &RustRegexEngine
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(pattern: &str, flags: &str, input: &str) -> RegexTestRequest {
        RegexTestRequest {
            pattern: pattern.to_owned(),
            flags: flags.to_owned(),
            input: input.to_owned(),
            max_matches: None,
        }
    }

    #[test]
    fn reports_matches_named_groups_and_line_column() {
        let result = RustRegexEngine
            .test(&request(
                r"(?P<word>\w+)=(\d+)",
                "",
                "alpha=1\nbeta=22",
            ))
            .expect("valid pattern");
        assert_eq!(result.match_count, 2);
        assert!(!result.truncated);
        assert_eq!(result.line_count, 2);
        assert_eq!(result.engine, "rust-regex");

        let first = &result.matches[0];
        assert_eq!((first.line, first.column), (1, 1));
        assert_eq!(first.span.text, "alpha=1");
        assert_eq!(first.groups.len(), 2);
        assert_eq!(first.groups[0].name.as_deref(), Some("word"));
        assert_eq!(first.groups[0].span.as_ref().unwrap().text, "alpha");
        assert_eq!(first.groups[1].span.as_ref().unwrap().text, "1");

        let second = &result.matches[1];
        assert_eq!((second.line, second.column), (2, 1));
        assert_eq!(second.span.start, 8);
        assert_eq!(second.span.end, 15);
    }

    #[test]
    fn honours_flags_and_rejects_unknown_flags() {
        let insensitive = RustRegexEngine
            .test(&request("hello", "i", "HELLO hello"))
            .expect("i flag");
        assert_eq!(insensitive.match_count, 2);

        let dotall = RustRegexEngine
            .test(&request("a.b", "s", "a\nb"))
            .expect("s flag");
        assert_eq!(dotall.match_count, 1);

        let verbose = RustRegexEngine
            .test(&request("a # comment\n b", "x", "ab"))
            .expect("x flag");
        assert_eq!(verbose.match_count, 1);

        let err = RustRegexEngine
            .test(&request("a", "z", "a"))
            .expect_err("unknown flag");
        assert_eq!(err.details().code, "INVALID_FLAG");
    }

    #[test]
    fn reports_unsupported_syntax_with_feature_and_position() {
        let err = RustRegexEngine
            .test(&request("foo(?=bar)", "", "foobar"))
            .expect_err("lookahead");
        let details = err.details();
        assert_eq!(details.code, "UNSUPPORTED_SYNTAX");
        assert_eq!(details.feature, Some("lookahead"));
        assert_eq!(details.position, Some(3));

        let err = RustRegexEngine
            .test(&request("(a)\\1", "", "aa"))
            .expect_err("backreference");
        assert_eq!(err.details().feature, Some("backreferences"));

        let err = RustRegexEngine
            .test(&request("[unclosed", "", "a"))
            .expect_err("invalid pattern");
        assert_eq!(err.details().code, "INVALID_PATTERN");
        assert_eq!(err.details().position, None);
    }

    #[test]
    fn uses_utf16_offsets_for_non_bmp_characters() {
        let result = RustRegexEngine
            .test(&request("b", "", "😀b"))
            .expect("match after emoji");
        assert_eq!(result.input_chars, 2);
        assert_eq!(result.input_bytes, 5);
        assert_eq!(
            (result.matches[0].span.start, result.matches[0].span.end),
            (2, 3)
        );
        assert_eq!(result.matches[0].column, 2);
    }

    #[test]
    fn enforces_caps_and_reports_truncation() {
        let long_pattern = "a".repeat(4097);
        let err = RustRegexEngine
            .test(&request(&long_pattern, "", "a"))
            .expect_err("pattern too long");
        assert_eq!(err.details().code, "PATTERN_TOO_LONG");

        let large_input = "a".repeat(2_000_001);
        let err = RustRegexEngine
            .test(&request("a", "", &large_input))
            .expect_err("input too large");
        assert_eq!(err.details().code, "INPUT_TOO_LARGE");

        let mut capped = request("a", "", "aaa");
        capped.max_matches = Some(2);
        let result = RustRegexEngine.test(&capped).expect("capped matches");
        assert_eq!(result.match_count, 2);
        assert!(result.truncated);
    }

    #[test]
    fn catastrophic_backtracking_pattern_remains_linear() {
        let input = format!("{}!", "a".repeat(60));
        let result = RustRegexEngine
            .test(&request("(a+)+$", "", &input))
            .expect("linear-time engine never backtracks exponentially");
        assert_eq!(result.match_count, 0);
        assert!(result.elapsed_ms < 2_000);
    }
}

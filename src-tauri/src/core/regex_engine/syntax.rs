#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedConstruct {
    pub feature: &'static str,
    pub position: usize,
}

/// Locates syntax the Rust `regex` engine cannot compile, reporting the exact
/// byte offset in the pattern. Only consulted when compilation fails, so valid
/// patterns (including escapes or `x`-mode comments) are never falsely rejected.
pub fn find_unsupported(pattern: &str) -> Option<UnsupportedConstruct> {
    let bytes = pattern.as_bytes();
    let mut in_class = false;
    let mut index = 0;

    while index < bytes.len() {
        match bytes[index] {
            b'\\' => {
                if !in_class && index + 1 < bytes.len() {
                    let next = bytes[index + 1];
                    if next.is_ascii_digit() && next != b'0' {
                        return Some(UnsupportedConstruct {
                            feature: "backreferences",
                            position: index,
                        });
                    }
                }
                index += 2;
            }
            b'[' if !in_class => {
                in_class = true;
                index += 1;
                // In Rust regex, `[]...]` starts a class whose first member is `]`.
                if index < bytes.len() && bytes[index] == b']' {
                    index += 1;
                }
            }
            b']' if in_class => {
                in_class = false;
                index += 1;
            }
            b'(' if !in_class && bytes.get(index + 1) == Some(&b'?') => {
                let construct = match bytes.get(index + 2) {
                    Some(b'=') | Some(b'!') => Some("lookahead"),
                    Some(b'<') if matches!(bytes.get(index + 3), Some(b'=') | Some(b'!')) => {
                        Some("lookbehind")
                    }
                    Some(b'>') => Some("atomic_groups"),
                    Some(b'(') => Some("conditional"),
                    _ => None,
                };
                if let Some(feature) = construct {
                    return Some(UnsupportedConstruct {
                        feature,
                        position: index,
                    });
                }
                index += 2;
            }
            _ => index += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_lookahead_and_lookbehind_positions() {
        assert_eq!(
            find_unsupported("a(?=b)"),
            Some(UnsupportedConstruct {
                feature: "lookahead",
                position: 1,
            })
        );
        assert_eq!(
            find_unsupported("(?<!a)b"),
            Some(UnsupportedConstruct {
                feature: "lookbehind",
                position: 0,
            })
        );
    }

    #[test]
    fn detects_backreferences_atomic_and_conditional() {
        assert_eq!(
            find_unsupported("(a)\\1").unwrap().feature,
            "backreferences"
        );
        assert_eq!(find_unsupported("(?>a)").unwrap().feature, "atomic_groups");
        assert_eq!(
            find_unsupported("(a)(?(1)b|c)").unwrap().feature,
            "conditional"
        );
    }

    #[test]
    fn ignores_escaped_parens_and_character_classes() {
        assert_eq!(find_unsupported(r"\(?=a\)"), None);
        assert_eq!(find_unsupported(r"[(?=a)\1]"), None);
        assert_eq!(find_unsupported("[]?=a]"), None);
        assert_eq!(find_unsupported("(?P<word>\\w+)"), None);
    }
}

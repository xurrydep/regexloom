use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuiltinPattern {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub pattern: &'static str,
    pub flags: &'static str,
    pub sample_text: &'static str,
    pub description: &'static str,
    pub engine: &'static str,
}

/// Every entry is compiled and matched against its own sample text in unit tests.
/// Descriptions state practical approximations rather than full RFC validation.
pub const BUILTIN_PATTERNS: &[BuiltinPattern] = &[
    BuiltinPattern {
        id: "basic-email",
        name: "Email (practical)",
        category: "Web",
        pattern: r"[\w.+-]+@[\w-]+\.[\w.-]+",
        flags: "",
        sample_text: "ada@example.com, dev@sub.domain.org",
        description: "Common email-like shape; intentionally not full RFC 5322 validation.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "http-url",
        name: "HTTP(S) URL",
        category: "Web",
        pattern: r"https?://[^\s/$.?#].[^\s]*",
        flags: "",
        sample_text: "Docs: https://example.com/guide?q=rust and http://localhost:1420/",
        description: "Matches simple http:// and https:// URLs up to whitespace.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "html-tag",
        name: "HTML opening tag",
        category: "Web",
        pattern: r"<[A-Za-z][A-Za-z0-9]*(?:\s[^>]*)?>",
        flags: "",
        sample_text: "<div class=\"box\">hello <span>world</span></div>",
        description: "Simple opening tag matcher; does not parse nested HTML.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "ipv4",
        name: "IPv4 address",
        category: "Network",
        pattern: r"\b(?:25[0-5]|2[0-4]\d|1\d{2}|[1-9]?\d)(?:\.(?:25[0-5]|2[0-4]\d|1\d{2}|[1-9]?\d)){3}\b",
        flags: "",
        sample_text: "gateway 192.168.1.1, dns 8.8.8.8",
        description: "Dotted IPv4 octets in the 0-255 range.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "e164-phone",
        name: "E.164 phone number",
        category: "Network",
        pattern: r"\+[1-9]\d{7,14}",
        flags: "",
        sample_text: "Contact +14155552671 or +4915112345678",
        description: "International '+' prefix followed by 8-15 digits.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "uuid-v4",
        name: "UUID v4",
        category: "Identifiers",
        pattern: r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12}",
        flags: "",
        sample_text: "id=550e8400-e29b-41d4-a716-446655440000",
        description: "Version 4 UUID hex layout (does not check all variant bits).",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "identifier",
        name: "Programming identifier",
        category: "Identifiers",
        pattern: r"[A-Za-z_][A-Za-z0-9_]*",
        flags: "",
        sample_text: "let user_id = 42;",
        description: "ASCII identifier starting with a letter or underscore.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "semver",
        name: "Semantic version",
        category: "Dates & Numbers",
        pattern: r"\b(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?\b",
        flags: "",
        sample_text: "v2.5.0, 1.0.0-beta.1+build.7",
        description: "Major.minor.patch with optional prerelease and build metadata.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "iso-date",
        name: "ISO date (YYYY-MM-DD)",
        category: "Dates & Numbers",
        pattern: r"\b\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])\b",
        flags: "",
        sample_text: "2026-12-27 and 2025-01-31",
        description: "Calendar-shaped date; leap days and month lengths are not checked.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "hex-color",
        name: "Hex color",
        category: "Dates & Numbers",
        pattern: r"#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})\b",
        flags: "",
        sample_text: "palette: #fff, #58a6ff, #12345",
        description: "Three- or six-digit hexadecimal CSS color literal.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "log-level",
        name: "Log level",
        category: "Text & Logs",
        pattern: r"\b(?:TRACE|DEBUG|INFO|WARN|ERROR)\b",
        flags: "",
        sample_text: "INFO started\nERROR connection failed\nWARN retrying",
        description: "Common uppercase severity labels in plain logs.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "slug",
        name: "URL slug",
        category: "Text & Logs",
        pattern: r"\b[a-z0-9]+(?:-[a-z0-9]+)*\b",
        flags: "",
        sample_text: "offline-local-first, regex-loom",
        description: "Lowercase hyphen-separated words.",
        engine: "rust-regex",
    },
    BuiltinPattern {
        id: "quoted-string",
        name: "Double-quoted string",
        category: "Text & Logs",
        pattern: r#""(?:[^"\\]|\\.)*""#,
        flags: "",
        sample_text: r#"name: "Ada \"Lovelace\"""#,
        description: "Quoted text with backslash escapes.",
        engine: "rust-regex",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::regex_engine::{default_engine, RegexTestRequest};

    #[test]
    fn every_builtin_pattern_compiles_and_matches_its_sample() {
        assert!(BUILTIN_PATTERNS.len() >= 10);
        for entry in BUILTIN_PATTERNS {
            let result = default_engine()
                .test(&RegexTestRequest {
                    pattern: entry.pattern.to_owned(),
                    flags: entry.flags.to_owned(),
                    input: entry.sample_text.to_owned(),
                    max_matches: Some(5),
                })
                .unwrap_or_else(|error| panic!("builtin '{}' failed: {error}", entry.id));
            assert!(
                result.match_count > 0,
                "builtin '{}' did not match its sample text",
                entry.id
            );
        }
    }
}

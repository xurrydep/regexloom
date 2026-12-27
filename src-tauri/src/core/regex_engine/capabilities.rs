use serde::{Deserialize, Serialize};

pub const MAX_PATTERN_LEN: usize = 4_096;
pub const MAX_INPUT_BYTES: usize = 2_000_000;
pub const DEFAULT_TIMEOUT_MS: u64 = 2_000;
pub const DEFAULT_MAX_MATCHES: usize = 1_000;
pub const HARD_MAX_MATCHES: usize = 5_000;

/// Capabilities are reported by the backend; the UI must never hard-code engine support.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineCapabilities {
    pub id: &'static str,
    pub name: &'static str,
    pub lookaround: bool,
    pub backreferences: bool,
    pub atomic_groups: bool,
    pub conditional: bool,
    pub unicode: bool,
    pub redos_safe: bool,
    pub max_pattern_len: usize,
    pub max_input_bytes: usize,
    pub timeout_ms: u64,
    pub supported_flags: &'static [&'static str],
}

impl EngineCapabilities {
    pub fn rust_regex() -> Self {
        Self {
            id: "rust-regex",
            name: "Rust regex (linear time)",
            lookaround: false,
            backreferences: false,
            atomic_groups: false,
            conditional: false,
            unicode: true,
            redos_safe: true,
            max_pattern_len: MAX_PATTERN_LEN,
            max_input_bytes: MAX_INPUT_BYTES,
            timeout_ms: DEFAULT_TIMEOUT_MS,
            supported_flags: &["i", "m", "s", "x"],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_regex_reports_honest_capabilities() {
        let caps = EngineCapabilities::rust_regex();
        assert_eq!(caps.id, "rust-regex");
        assert!(!caps.lookaround);
        assert!(!caps.backreferences);
        assert!(!caps.atomic_groups);
        assert!(!caps.conditional);
        assert!(caps.unicode);
        assert!(caps.redos_safe);
        assert_eq!(caps.supported_flags, &["i", "m", "s", "x"]);
        assert_eq!(caps.max_input_bytes, 2_000_000);
    }
}

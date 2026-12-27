mod capabilities;
mod engine;
mod error;
mod offsets;
mod syntax;
mod types;

pub use capabilities::EngineCapabilities;
pub use engine::{default_engine, RegexEngine, RustRegexEngine};
pub use error::{EngineError, EngineErrorDetails};
pub use types::{GroupCapture, MatchInfo, RegexTestRequest, RegexTestResult, Span};

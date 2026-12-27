mod parser;
mod types;

pub(crate) use types::ParseErrorDetails;
pub use types::{ParseError, ParseNode, ParseRequest, ParseResult};

pub fn parse_pattern(request: &ParseRequest) -> Result<ParseResult, ParseError> {
    parser::parse(request)
}

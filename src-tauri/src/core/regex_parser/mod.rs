mod parser;
mod types;

pub use types::{ParseError, ParseRequest, ParseResult};

pub fn parse_pattern(request: &ParseRequest) -> Result<ParseResult, ParseError> {
    parser::parse(request)
}

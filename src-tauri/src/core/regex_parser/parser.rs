use regex::{Regex, RegexBuilder};

use crate::core::regex_engine::{find_unsupported, EngineCapabilities};

use super::types::{ParseError, ParseNode, ParseRequest, ParseResult};

#[derive(Debug, Clone, Copy)]
struct ParseFlags {
    extended: bool,
}

pub fn parse(request: &ParseRequest) -> Result<ParseResult, ParseError> {
    let caps = EngineCapabilities::rust_regex();
    if request.pattern.len() > caps.max_pattern_len {
        return Err(ParseError::PatternTooLong {
            limit: caps.max_pattern_len,
        });
    }
    for flag in request.flags.chars() {
        if !caps.supported_flags.contains(&flag.to_string().as_str()) {
            return Err(ParseError::Syntax {
                position: 0,
                detail: format!("unknown flag '{flag}' in flags string"),
            });
        }
    }

    let compiled = build_regex(request)
        .map_err(|error| map_compile_error(&request.pattern, &error.to_string()))?;
    // Drop the compiled regex immediately; it only serves as the engine authority.
    drop(compiled);

    let mut parser = Parser {
        source: request.pattern.as_str(),
        pos: 0,
        next_id: 0,
    };
    let root_child = parser.parse_alternation(ParseFlags {
        extended: request.flags.contains('x'),
    })?;
    if parser.pos < request.pattern.len() {
        return Err(ParseError::Syntax {
            position: parser.pos,
            detail: "unexpected character".to_owned(),
        });
    }

    let root = ParseNode {
        id: parser.allocate_id(),
        kind: "pattern",
        label: "Pattern".to_owned(),
        detail: format!("Engine: {} · flags: {}", caps.id, request.flags),
        start: 0,
        end: request.pattern.len(),
        children: vec![root_child],
    };
    let node_count = count_nodes(&root);

    Ok(ParseResult {
        engine: caps.id,
        pattern: request.pattern.clone(),
        flags: request.flags.clone(),
        root,
        redos_safe: caps.redos_safe,
        node_count,
    })
}

fn build_regex(request: &ParseRequest) -> Result<Regex, regex::Error> {
    let mut builder = RegexBuilder::new(&request.pattern);
    builder.unicode(true);
    for flag in request.flags.chars() {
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
            _ => {}
        }
    }
    builder.build()
}

fn map_compile_error(pattern: &str, error_text: &str) -> ParseError {
    if let Some(unsupported) = find_unsupported(pattern) {
        return ParseError::UnsupportedSyntax {
            feature: unsupported.feature,
            position: unsupported.position,
        };
    }
    ParseError::Syntax {
        position: extract_error_position(pattern, error_text).unwrap_or(0),
        detail: error_text.to_owned(),
    }
}

/// Extracts the exact byte offset from the `regex` crate's caret diagnostic
/// when the pattern is a single line. Returns `None` rather than guessing.
fn extract_error_position(pattern: &str, error_text: &str) -> Option<usize> {
    let lines: Vec<&str> = error_text.lines().collect();
    if lines.len() < 3 || lines[0].trim() != "regex parse error:" {
        return None;
    }
    let source_indent = lines[1].len() - lines[1].trim_start().len();
    if lines[1].trim() != pattern {
        return None;
    }
    let caret_indent = lines[2].len() - lines[2].trim_start().len();
    if !lines[2].trim_start().starts_with('^') {
        return None;
    }
    let char_offset = lines[2][..caret_indent]
        .chars()
        .count()
        .checked_sub(lines[1][..source_indent].chars().count())?;
    pattern
        .char_indices()
        .nth(char_offset)
        .map(|(byte_offset, _)| byte_offset)
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
    next_id: usize,
}

impl<'a> Parser<'a> {
    fn allocate_id(&mut self) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn node(
        &mut self,
        kind: &'static str,
        label: String,
        detail: String,
        start: usize,
        end: usize,
        children: Vec<ParseNode>,
    ) -> ParseNode {
        ParseNode {
            id: self.allocate_id(),
            kind,
            label,
            detail,
            start,
            end,
            children,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.source.as_bytes().get(self.pos + offset).copied()
    }

    fn syntax_error(&self, detail: impl Into<String>) -> ParseError {
        ParseError::Syntax {
            position: self.pos,
            detail: detail.into(),
        }
    }

    fn take_char(&mut self) -> Option<char> {
        let remainder = self.source.get(self.pos..)?;
        let ch = remainder.chars().next()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_extended_trivia(&mut self) {
        loop {
            while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
                self.pos += 1;
            }
            if self.peek() == Some(b'#') {
                while let Some(byte) = self.peek() {
                    self.pos += 1;
                    if byte == b'\n' {
                        break;
                    }
                }
                continue;
            }
            break;
        }
    }

    fn parse_alternation(&mut self, flags: ParseFlags) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        let mut branches = vec![self.parse_sequence(flags)?];
        while self.peek() == Some(b'|') {
            self.pos += 1;
            branches.push(self.parse_sequence(flags)?);
        }
        if branches.len() == 1 {
            return Ok(branches.remove(0));
        }
        let count = branches.len();
        Ok(self.node(
            "alternation",
            "Alternation".to_owned(),
            format!("Matches any one of {count} branches"),
            start,
            self.pos,
            branches,
        ))
    }

    fn parse_sequence(&mut self, flags: ParseFlags) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        let mut items = Vec::new();
        loop {
            if flags.extended {
                self.skip_extended_trivia();
            }
            if matches!(self.peek(), None | Some(b')' | b'|')) {
                break;
            }
            items.push(self.parse_item(flags)?);
        }
        if items.is_empty() {
            return Ok(self.node(
                "empty",
                "Empty match".to_owned(),
                "Matches zero characters".to_owned(),
                start,
                self.pos,
                Vec::new(),
            ));
        }
        if items.len() == 1 {
            return Ok(items.remove(0));
        }
        let count = items.len();
        Ok(self.node(
            "sequence",
            "Sequence".to_owned(),
            format!("{count} items in order"),
            start,
            self.pos,
            items,
        ))
    }

    fn parse_item(&mut self, flags: ParseFlags) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        let atom = self.parse_atom(flags)?;
        if flags.extended {
            self.skip_extended_trivia();
        }
        let quantifier = match self.peek() {
            Some(b'*') => {
                self.pos += 1;
                Some(("Zero or more", "0 or more times".to_owned()))
            }
            Some(b'+') => {
                self.pos += 1;
                Some(("One or more", "1 or more times".to_owned()))
            }
            Some(b'?') => {
                self.pos += 1;
                Some(("Zero or one", "0 or 1 times".to_owned()))
            }
            Some(b'{') => Some(self.parse_counted_quantifier()?),
            _ => None,
        };
        let Some((label, detail)) = quantifier else {
            return Ok(atom);
        };
        if flags.extended {
            self.skip_extended_trivia();
        }
        let lazy = self.peek() == Some(b'?');
        if lazy {
            self.pos += 1;
        }
        let mode = if lazy {
            "lazy (as few as possible)"
        } else {
            "greedy"
        };
        Ok(self.node(
            "quantifier",
            label.to_owned(),
            format!("{detail}, {mode}"),
            start,
            self.pos,
            vec![atom],
        ))
    }

    fn parse_counted_quantifier(&mut self) -> Result<(&'static str, String), ParseError> {
        let start = self.pos;
        self.pos += 1;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b',') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if self.peek() != Some(b'}') {
            return Err(self.syntax_error("unclosed counted repetition"));
        }
        self.pos += 1;
        let raw = &self.source[start..self.pos];
        Ok(("Repetition", format!("Repeats {raw}")))
    }

    fn parse_atom(&mut self, flags: ParseFlags) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        match self.peek() {
            Some(b'(') => self.parse_group(flags),
            Some(b'[') => self.parse_char_class(),
            Some(b'\\') => self.parse_escape(),
            Some(b'.') => {
                self.pos += 1;
                Ok(self.node(
                    "any",
                    "Any character".to_owned(),
                    "Matches any character (newline depends on the s flag)".to_owned(),
                    start,
                    self.pos,
                    Vec::new(),
                ))
            }
            Some(b'^') => {
                self.pos += 1;
                Ok(self.node(
                    "anchor",
                    "Start anchor".to_owned(),
                    "^ matches start of text (or each line with m)".to_owned(),
                    start,
                    self.pos,
                    Vec::new(),
                ))
            }
            Some(b'$') => {
                self.pos += 1;
                Ok(self.node(
                    "anchor",
                    "End anchor".to_owned(),
                    "$ matches end of text (or each line with m)".to_owned(),
                    start,
                    self.pos,
                    Vec::new(),
                ))
            }
            Some(_) => {
                let ch = self.take_char().expect("peek returned a character");
                Ok(self.node(
                    "literal",
                    format!("Literal {ch:?}"),
                    "Matches this character literally".to_owned(),
                    start,
                    self.pos,
                    Vec::new(),
                ))
            }
            None => Err(self.syntax_error("unexpected end of pattern")),
        }
    }

    fn parse_char_class(&mut self) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        self.pos += 1;
        let negated = self.peek() == Some(b'^');
        if negated {
            self.pos += 1;
        }
        if self.peek() == Some(b']') {
            self.pos += 1;
        }
        loop {
            match self.peek() {
                None => {
                    return Err(ParseError::Syntax {
                        position: start,
                        detail: "unclosed character class".to_owned(),
                    });
                }
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                Some(b'\\') => {
                    self.pos += 1;
                    self.take_char().ok_or_else(|| ParseError::Syntax {
                        position: self.pos,
                        detail: "trailing backslash in character class".to_owned(),
                    })?;
                }
                Some(_) => {
                    self.pos += 1;
                }
            }
        }
        let raw = &self.source[start..self.pos];
        let label = if negated {
            "Negated character class"
        } else {
            "Character class"
        };
        Ok(self.node(
            "charClass",
            label.to_owned(),
            raw.to_owned(),
            start,
            self.pos,
            Vec::new(),
        ))
    }

    fn parse_escape(&mut self) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        self.pos += 1;
        let Some(ch) = self.take_char() else {
            return Err(ParseError::Syntax {
                position: start,
                detail: "trailing backslash".to_owned(),
            });
        };
        if matches!(ch, 'p' | 'P') && self.peek() == Some(b'{') {
            while let Some(byte) = self.peek() {
                self.pos += 1;
                if byte == b'}' {
                    break;
                }
            }
            return Ok(self.node(
                "unicodeClass",
                "Unicode property".to_owned(),
                self.source[start..self.pos].to_owned(),
                start,
                self.pos,
                Vec::new(),
            ));
        }
        let description = match ch {
            'd' => Some(("Digit", "Matches a decimal digit")),
            'D' => Some(("Non-digit", "Matches anything except a decimal digit")),
            'w' => Some(("Word character", "Matches a Unicode word character")),
            'W' => Some((
                "Non-word character",
                "Matches anything except a word character",
            )),
            's' => Some(("Whitespace", "Matches a Unicode whitespace character")),
            'S' => Some(("Non-whitespace", "Matches anything except whitespace")),
            'b' => Some(("Word boundary", "\\b matches a word boundary")),
            'B' => Some(("Not a word boundary", "\\B matches where \\b does not")),
            'A' => Some(("Start of text", "\\A matches only at the start of the text")),
            'z' => Some(("End of text", "\\z matches only at the end of the text")),
            'n' => Some(("Newline", "Matches a line feed (\\n)")),
            't' => Some(("Tab", "Matches a tab (\\t)")),
            'r' => Some(("Carriage return", "Matches a carriage return (\\r)")),
            _ => None,
        };
        if let Some((label, detail)) = description {
            let kind = if matches!(ch, 'b' | 'B' | 'A' | 'z') {
                "anchor"
            } else {
                "escape"
            };
            return Ok(self.node(
                kind,
                label.to_owned(),
                detail.to_owned(),
                start,
                self.pos,
                Vec::new(),
            ));
        }
        Ok(self.node(
            "literal",
            format!("Escaped {ch:?}"),
            "Matches this character literally".to_owned(),
            start,
            self.pos,
            Vec::new(),
        ))
    }

    fn parse_group(&mut self, outer: ParseFlags) -> Result<ParseNode, ParseError> {
        let start = self.pos;
        self.pos += 1;
        let mut label = "Capturing group";
        let mut detail = "Groups and captures the matched text";
        let mut flags = outer;

        if self.peek() == Some(b'?') {
            self.pos += 1;
            match self.peek() {
                Some(b':') => {
                    self.pos += 1;
                    label = "Non-capturing group";
                    detail = "Groups without capturing";
                }
                Some(b'P') if self.peek_at(1) == Some(b'<') => {
                    self.pos += 2;
                    let name = self.read_group_name()?;
                    label = "Named capturing group";
                    detail = "Captures matched text as";
                    return self.finish_group(start, label, format!("{detail} '{name}'"), flags);
                }
                Some(b'<') if matches!(self.peek_at(1), Some(b'=' | b'!')) => {
                    return Err(ParseError::UnsupportedSyntax {
                        feature: "lookbehind",
                        position: start,
                    });
                }
                Some(b'<') => {
                    self.pos += 1;
                    let name = self.read_group_name()?;
                    label = "Named capturing group";
                    detail = "Captures matched text as";
                    return self.finish_group(start, label, format!("{detail} '{name}'"), flags);
                }
                Some(b'=') | Some(b'!') => {
                    return Err(ParseError::UnsupportedSyntax {
                        feature: "lookahead",
                        position: start,
                    });
                }
                Some(b'>') => {
                    return Err(ParseError::UnsupportedSyntax {
                        feature: "atomic_groups",
                        position: start,
                    });
                }
                Some(b'(') => {
                    return Err(ParseError::UnsupportedSyntax {
                        feature: "conditional",
                        position: start,
                    });
                }
                _ => {
                    let flag_start = self.pos;
                    while matches!(
                        self.peek(),
                        Some(b'i' | b'm' | b's' | b'U' | b'u' | b'x' | b'-')
                    ) {
                        self.pos += 1;
                    }
                    if self.pos == flag_start {
                        return Err(self.syntax_error("unknown group option"));
                    }
                    let flag_text = &self.source[flag_start..self.pos];
                    if self.peek() == Some(b')') {
                        self.pos += 1;
                        return Ok(self.node(
                            "flag",
                            "Flag directive".to_owned(),
                            format!("Applies flags ({flag_text}) for the rest of the group"),
                            start,
                            self.pos,
                            Vec::new(),
                        ));
                    }
                    if self.peek() != Some(b':') {
                        return Err(self.syntax_error("expected ':' or ')' after flags"));
                    }
                    self.pos += 1;
                    flags = ParseFlags {
                        extended: outer.extended || flag_text.contains('x'),
                    };
                    let flag_detail = format!("Flags ({flag_text}) apply inside this group");
                    return self.finish_group(start, "Scoped flags group", flag_detail, flags);
                }
            }
        }

        self.finish_group(start, label, detail.to_owned(), flags)
    }

    fn read_group_name(&mut self) -> Result<String, ParseError> {
        let start = self.pos;
        while let Some(byte) = self.peek() {
            self.pos += 1;
            if byte == b'>' {
                return Ok(self.source[start..self.pos - 1].to_owned());
            }
        }
        Err(self.syntax_error("unclosed group name"))
    }

    fn finish_group(
        &mut self,
        start: usize,
        label: &'static str,
        detail: String,
        flags: ParseFlags,
    ) -> Result<ParseNode, ParseError> {
        let body = self.parse_alternation(flags)?;
        if self.peek() != Some(b')') {
            return Err(self.syntax_error("unclosed group"));
        }
        self.pos += 1;
        Ok(self.node(
            "group",
            label.to_owned(),
            detail,
            start,
            self.pos,
            vec![body],
        ))
    }
}

fn count_nodes(node: &ParseNode) -> usize {
    1 + node.children.iter().map(count_nodes).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_pattern(pattern: &str, flags: &str) -> Result<ParseResult, ParseError> {
        parse(&ParseRequest {
            pattern: pattern.to_owned(),
            flags: flags.to_owned(),
        })
    }

    #[test]
    fn builds_explanation_tree_for_groups_and_quantifiers() {
        let parsed = parse_pattern(r"(?P<word>\w+)=\d{2,4}", "").expect("valid pattern");
        assert_eq!(parsed.engine, "rust-regex");
        assert!(parsed.redos_safe);
        assert!(parsed.node_count >= 8);
        assert_eq!(parsed.root.start, 0);
        assert_eq!(parsed.root.end, r"(?P<word>\w+)=\d{2,4}".len());

        let sequence = &parsed.root.children[0];
        assert_eq!(sequence.kind, "sequence");
        assert_eq!(sequence.children[0].label, "Named capturing group");
        assert_eq!(sequence.children[1].label, "Literal '='");
        assert_eq!(sequence.children[2].kind, "quantifier");
        assert!(sequence.children[2].detail.contains("2,4"));
    }

    #[test]
    fn reports_exact_position_for_unsupported_and_invalid_syntax() {
        let err = parse_pattern("ab(?=c)", "").expect_err("lookahead");
        assert_eq!(err.details().code, "UNSUPPORTED_SYNTAX");
        assert_eq!(err.details().position, Some(2));

        let err = parse_pattern("a[unclosed", "").expect_err("invalid class");
        assert_eq!(err.details().code, "PARSE_ERROR");
        assert_eq!(err.details().position, Some(1));
    }

    #[test]
    fn handles_alternation_flags() {
        let parsed = parse_pattern(r"^([a-z]+|foo)$", "i").expect("valid pattern");
        // Root has one child: the sequence node
        let sequence = &parsed.root.children[0];
        assert_eq!(sequence.kind, "sequence");
        // The sequence starts with an anchor (^), then has the group, then another anchor ($)
        // children[0] is the start anchor, children[1] is the group
        let anchor = &sequence.children[0];
        assert_eq!(anchor.kind, "anchor");
        // The group contains the alternation inside
        let group = &sequence.children[1];
        assert_eq!(group.kind, "group");
        assert_eq!(group.children.len(), 1);
        // First child is the alternation inside the group
        let alt = &group.children[0];
        assert_eq!(alt.kind, "alternation");
        assert_eq!(alt.children.len(), 2);
    }
}

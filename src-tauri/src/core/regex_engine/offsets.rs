#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub utf16_offset: usize,
    pub line: usize,
    pub column: usize,
}

/// Maps ascending byte offsets in `input` to UTF-16 offsets and line/column
/// in a single O(n) pass across the input.
pub struct OffsetMapper<'a> {
    input: &'a str,
    byte_cursor: usize,
    utf16_cursor: usize,
    line: usize,
    column: usize,
}

impl<'a> OffsetMapper<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            byte_cursor: 0,
            utf16_cursor: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn position_at(&mut self, byte_offset: usize) -> Option<Position> {
        if byte_offset < self.byte_cursor || byte_offset > self.input.len() {
            return None;
        }
        for ch in self.input[self.byte_cursor..byte_offset].chars() {
            self.byte_cursor += ch.len_utf8();
            self.utf16_cursor += ch.len_utf16();
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
        Some(Position {
            utf16_offset: self.utf16_cursor,
            line: self.line,
            column: self.column,
        })
    }
}

pub fn count_lines(input: &str) -> usize {
    if input.is_empty() {
        return 0;
    }
    input.bytes().filter(|&byte| byte == b'\n').count() + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_utf8_to_utf16_offsets_and_lines() {
        let input = "a😀\nb";
        let mut mapper = OffsetMapper::new(input);
        assert_eq!(
            mapper.position_at(1),
            Some(Position {
                utf16_offset: 1,
                line: 1,
                column: 2,
            })
        );
        assert_eq!(
            mapper.position_at(5),
            Some(Position {
                utf16_offset: 3,
                line: 1,
                column: 3,
            })
        );
        assert_eq!(
            mapper.position_at(6),
            Some(Position {
                utf16_offset: 4,
                line: 2,
                column: 1,
            })
        );
        assert_eq!(
            mapper.position_at(7),
            Some(Position {
                utf16_offset: 5,
                line: 2,
                column: 2,
            })
        );
    }

    #[test]
    fn rejects_non_monotonic_offsets() {
        let mut mapper = OffsetMapper::new("abcdef");
        assert!(mapper.position_at(3).is_some());
        assert_eq!(mapper.position_at(2), None);
    }

    #[test]
    fn counts_lines() {
        assert_eq!(count_lines(""), 0);
        assert_eq!(count_lines("one"), 1);
        assert_eq!(count_lines("one\ntwo\n"), 3);
    }
}

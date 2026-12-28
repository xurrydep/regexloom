use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::AppError;

pub const MAX_TEXT_BYTES: usize = 2_000_000;
const MAX_UNICODE_ITEMS: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextAction {
    Base64Encode,
    Base64Decode,
    UrlEncode,
    UrlDecode,
    HtmlEncode,
    HtmlDecode,
    Sha256,
    UpperCase,
    LowerCase,
    TrimLines,
    CollapseWhitespace,
    RemoveEmptyLines,
    SortLinesAsc,
    SortLinesDesc,
    DedupeLines,
    ToLf,
    ToCrLf,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextProcessRequest {
    pub action: TextAction,
    pub input: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextStats {
    pub bytes: usize,
    pub chars: usize,
    pub words: usize,
    pub lines: usize,
    pub whitespace: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextProcessResult {
    pub output: String,
    pub stats: TextStats,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnicodeCharInfo {
    pub index: usize,
    pub character: String,
    pub code_point: String,
    pub utf8_hex: String,
    pub is_control: bool,
    pub is_whitespace: bool,
    pub is_alphabetic: bool,
    pub is_numeric: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnicodeInspectResult {
    pub items: Vec<UnicodeCharInfo>,
    pub total_chars: usize,
    pub truncated: bool,
}

pub fn text_stats(input: &str) -> TextStats {
    TextStats {
        bytes: input.len(),
        chars: input.chars().count(),
        words: input.split_whitespace().count(),
        lines: if input.is_empty() {
            0
        } else {
            input.lines().count()
        },
        whitespace: input.chars().filter(|ch| ch.is_whitespace()).count(),
    }
}

fn check_cap(input: &str) -> Result<(), AppError> {
    if input.len() > MAX_TEXT_BYTES {
        return Err(AppError::Validation(format!(
            "Input must be at most {MAX_TEXT_BYTES} bytes"
        )));
    }
    Ok(())
}

fn url_encode(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            output.push(char::from(*byte));
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn url_decode(input: &str) -> Result<String, AppError> {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err(AppError::Validation(
                    "Incomplete percent-encoding".to_owned(),
                ));
            }
            let high = hex_value(bytes[index + 1])
                .ok_or_else(|| AppError::Validation("Invalid percent-encoding".to_owned()))?;
            let low = hex_value(bytes[index + 2])
                .ok_or_else(|| AppError::Validation("Invalid percent-encoding".to_owned()))?;
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded)
        .map_err(|_| AppError::Validation("Decoded URL is not valid UTF-8".to_owned()))
}

fn html_encode(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(ch),
        }
    }
    output
}

fn html_decode_entity(entity: &str) -> Option<char> {
    match entity {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{00a0}'),
        _ => {
            let digits = entity.strip_prefix('#')?;
            let code = if let Some(hex) = digits.strip_prefix(['x', 'X']) {
                u32::from_str_radix(hex, 16).ok()?
            } else {
                digits.parse::<u32>().ok()?
            };
            char::from_u32(code)
        }
    }
}

fn html_decode(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('&') {
        output.push_str(&rest[..start]);
        let after_amp = &rest[start + 1..];
        if let Some(end) = after_amp.find(';') {
            let entity = &after_amp[..end];
            if let Some(decoded) = html_decode_entity(entity) {
                output.push(decoded);
                rest = &after_amp[end + 1..];
                continue;
            }
        }
        output.push('&');
        rest = after_amp;
    }
    output.push_str(rest);
    output
}

fn transform(input: &str, action: TextAction) -> String {
    match action {
        TextAction::UpperCase => input.to_uppercase(),
        TextAction::LowerCase => input.to_lowercase(),
        TextAction::TrimLines => input.lines().map(str::trim).collect::<Vec<_>>().join("\n"),
        TextAction::CollapseWhitespace => input.split_whitespace().collect::<Vec<_>>().join(" "),
        TextAction::RemoveEmptyLines => input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        TextAction::SortLinesAsc => {
            let mut lines: Vec<&str> = input.lines().collect();
            lines.sort_unstable();
            lines.join("\n")
        }
        TextAction::SortLinesDesc => {
            let mut lines: Vec<&str> = input.lines().collect();
            lines.sort_unstable_by(|a, b| b.cmp(a));
            lines.join("\n")
        }
        TextAction::DedupeLines => {
            let mut seen = std::collections::HashSet::new();
            input
                .lines()
                .filter(|line| seen.insert(*line))
                .collect::<Vec<_>>()
                .join("\n")
        }
        TextAction::ToLf => input.replace("\r\n", "\n").replace('\r', "\n"),
        TextAction::ToCrLf => input
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\n', "\r\n"),
        TextAction::Base64Encode
        | TextAction::Base64Decode
        | TextAction::UrlEncode
        | TextAction::UrlDecode
        | TextAction::HtmlEncode
        | TextAction::HtmlDecode
        | TextAction::Sha256 => unreachable!("codec actions are handled before transform"),
    }
}

pub fn process(request: &TextProcessRequest) -> Result<TextProcessResult, AppError> {
    check_cap(&request.input)?;
    let output = match request.action {
        TextAction::Base64Encode => STANDARD.encode(request.input.as_bytes()),
        TextAction::Base64Decode => {
            let bytes = STANDARD
                .decode(request.input.trim())
                .map_err(|_| AppError::Validation("Invalid base64 input".to_owned()))?;
            String::from_utf8(bytes)
                .map_err(|_| AppError::Validation("Base64 output is not valid UTF-8".to_owned()))?
        }
        TextAction::UrlEncode => url_encode(&request.input),
        TextAction::UrlDecode => url_decode(&request.input)?,
        TextAction::HtmlEncode => html_encode(&request.input),
        TextAction::HtmlDecode => html_decode(&request.input),
        TextAction::Sha256 => hex::encode(Sha256::digest(request.input.as_bytes())),
        other => transform(&request.input, other),
    };
    Ok(TextProcessResult {
        stats: text_stats(&output),
        output,
    })
}

pub fn unicode_inspect(input: &str) -> Result<UnicodeInspectResult, AppError> {
    check_cap(input)?;
    let total_chars = input.chars().count();
    let items = input
        .chars()
        .take(MAX_UNICODE_ITEMS)
        .enumerate()
        .map(|(index, ch)| {
            let mut bytes = [0_u8; 4];
            let encoded = ch.encode_utf8(&mut bytes);
            UnicodeCharInfo {
                index,
                character: ch.to_string(),
                code_point: format!("U+{:04X}", ch as u32),
                utf8_hex: hex::encode(encoded.as_bytes()),
                is_control: ch.is_control(),
                is_whitespace: ch.is_whitespace(),
                is_alphabetic: ch.is_alphabetic(),
                is_numeric: ch.is_numeric(),
            }
        })
        .collect();
    Ok(UnicodeInspectResult {
        items,
        total_chars,
        truncated: total_chars > MAX_UNICODE_ITEMS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(action: TextAction, input: &str) -> String {
        process(&TextProcessRequest {
            action,
            input: input.to_owned(),
        })
        .expect("process")
        .output
    }

    #[test]
    fn base64_round_trip_and_invalid_input() {
        let encoded = run(TextAction::Base64Encode, "merhaba ğŸ˜€");
        assert_eq!(run(TextAction::Base64Decode, &encoded), "merhaba ğŸ˜€");
        assert!(process(&TextProcessRequest {
            action: TextAction::Base64Decode,
            input: "!!!".to_owned(),
        })
        .is_err());
    }

    #[test]
    fn url_and_html_codecs_round_trip() {
        let input = "a b&c=\u{1F600}";
        let encoded = run(TextAction::UrlEncode, input);
        assert_eq!(encoded, "a%20b%26c%3D%F0%9F%98%80");
        assert_eq!(run(TextAction::UrlDecode, &encoded), input);
        assert_eq!(
            run(TextAction::HtmlEncode, "<a href=\"x\">&</a>"),
            "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;"
        );
        assert_eq!(
            run(TextAction::HtmlDecode, "&lt;a&gt;&#39;&#x1F600;"),
            "<a>'\u{1F600}"
        );
    }

    #[test]
    fn sha256_matches_known_digest() {
        assert_eq!(
            run(TextAction::Sha256, "abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn transforms_and_stats_are_accurate() {
        assert_eq!(run(TextAction::UpperCase, "abc"), "ABC");
        assert_eq!(run(TextAction::LowerCase, "ABC"), "abc");
        assert_eq!(run(TextAction::CollapseWhitespace, "  a \n  b  "), "a b");
        assert_eq!(run(TextAction::SortLinesAsc, "b\na\nc"), "a\nb\nc");
        assert_eq!(run(TextAction::DedupeLines, "a\nb\na"), "a\nb");
        assert_eq!(run(TextAction::RemoveEmptyLines, "a\n\n  \nb"), "a\nb");
        assert_eq!(run(TextAction::ToCrLf, "a\r\nb\nc"), "a\r\nb\r\nc");
        assert_eq!(run(TextAction::ToLf, "a\r\nb\r\nc"), "a\nb\nc");
        let stats = text_stats("one two\nthree");
        assert_eq!(
            (stats.bytes, stats.chars, stats.words, stats.lines),
            (13, 13, 3, 2)
        );
    }

    #[test]
    fn unicode_inspector_reports_codepoints_and_utf8() {
        let result = unicode_inspect("A\u{1F600}").expect("inspect");
        assert_eq!(result.total_chars, 2);
        assert_eq!(result.items[0].code_point, "U+0041");
        assert_eq!(result.items[1].code_point, "U+1F600");
        assert_eq!(result.items[1].utf8_hex, "f09f9880");
    }
}

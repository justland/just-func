//! The strict JSON reader of the parsing profile (spec/grammar.md §1).
//!
//! It is written here, and not taken from a general JSON library, because the
//! profile is part of the language: duplicate names, lone surrogates, numbers
//! out of range and deep nesting are rejected, never repaired.

use std::collections::BTreeMap;

use crate::data::Data;
use crate::error::{fail, Error, ErrorKind, Res};
use crate::number::{convert_number, scan_number};

/// Reads one document. `max_depth` is the depth budget (rule P9).
pub fn parse_json(text: &[u8], max_depth: u32) -> Result<Data, Error> {
    // P2: the whole text is UTF-8, checked before anything is read.
    let text = match std::str::from_utf8(text) {
        Ok(text) => text,
        Err(_) => return invalid("the document is not valid UTF-8"),
    };
    let mut reader = Reader {
        text,
        bytes: text.as_bytes(),
        pos: 0,
        max_depth,
    };
    reader.skip_whitespace();
    let value = reader.value(0)?;
    reader.skip_whitespace();
    if reader.pos != reader.bytes.len() {
        return invalid("unexpected content after the JSON value");
    }
    Ok(value)
}

fn invalid<T>(message: &str) -> Res<T> {
    fail(ErrorKind::InvalidJson, message)
}

struct Reader<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    max_depth: u32,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    /// `open` is the number of arrays and objects open around this value.
    fn value(&mut self, open: u32) -> Res<Data> {
        match self.peek() {
            Some(b'n') => self.literal("null", Data::Null),
            Some(b't') => self.literal("true", Data::Bool(true)),
            Some(b'f') => self.literal("false", Data::Bool(false)),
            Some(b'"') => Ok(Data::String(self.string()?)),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(b'[') => {
                self.enter(open)?;
                self.array(open + 1)
            }
            Some(b'{') => {
                self.enter(open)?;
                self.object(open + 1)
            }
            Some(_) => invalid("unexpected character"),
            None => invalid("unexpected end of the document"),
        }
    }

    fn enter(&self, open: u32) -> Res<()> {
        if open >= self.max_depth {
            return fail(
                ErrorKind::DepthLimitExceeded,
                "the document is nested deeper than the depth budget",
            );
        }
        Ok(())
    }

    fn literal(&mut self, word: &str, value: Data) -> Res<Data> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            invalid("unexpected character")
        }
    }

    fn number(&mut self) -> Res<Data> {
        let Some(end) = scan_number(self.bytes, self.pos) else {
            return invalid("malformed number");
        };
        let token = &self.text[self.pos..end];
        self.pos = end;
        match convert_number(token) {
            Some(value) => Ok(Data::Number(value)),
            None => invalid("the number is out of range"),
        }
    }

    fn array(&mut self, open: u32) -> Res<Data> {
        self.pos += 1; // [
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Data::List(items));
        }
        loop {
            self.skip_whitespace();
            items.push(self.value(open)?);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Data::List(items));
                }
                _ => return invalid("expected `,` or `]`"),
            }
        }
    }

    fn object(&mut self, open: u32) -> Res<Data> {
        self.pos += 1; // {
        let mut entries = BTreeMap::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Data::Object(entries));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some(b'"') {
                return invalid("expected a string as object name");
            }
            let key = self.string()?;
            // P3: found as soon as the second occurrence has been read.
            if entries.contains_key(&key) {
                return invalid("duplicate name in an object");
            }
            self.skip_whitespace();
            if self.peek() != Some(b':') {
                return invalid("expected `:`");
            }
            self.pos += 1;
            self.skip_whitespace();
            let value = self.value(open)?;
            entries.insert(key, value);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Data::Object(entries));
                }
                _ => return invalid("expected `,` or `}`"),
            }
        }
    }

    fn string(&mut self) -> Res<String> {
        self.pos += 1; // opening quote
        let mut out = String::new();
        let mut run_start = self.pos;
        loop {
            match self.peek() {
                None => return invalid("unterminated string"),
                Some(b'"') => {
                    out.push_str(&self.text[run_start..self.pos]);
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    out.push_str(&self.text[run_start..self.pos]);
                    self.pos += 1;
                    out.push(self.escape()?);
                    run_start = self.pos;
                }
                // P5: control characters only as escapes.
                Some(b) if b < 0x20 => return invalid("control character in a string"),
                // `"` and `\` are ASCII, so cutting the text at them keeps it valid UTF-8.
                Some(_) => self.pos += 1,
            }
        }
    }

    fn escape(&mut self) -> Res<char> {
        let Some(b) = self.peek() else {
            return invalid("unterminated string");
        };
        self.pos += 1;
        Ok(match b {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let first = self.hex4()?;
                // P4: surrogates only as a high one followed at once by a low one.
                let scalar = match first {
                    0xD800..=0xDBFF => {
                        if self.peek() != Some(b'\\') || self.bytes.get(self.pos + 1) != Some(&b'u') {
                            return invalid("lone surrogate in a string");
                        }
                        self.pos += 2;
                        let second = self.hex4()?;
                        if !(0xDC00..=0xDFFF).contains(&second) {
                            return invalid("lone surrogate in a string");
                        }
                        0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
                    }
                    0xDC00..=0xDFFF => return invalid("lone surrogate in a string"),
                    other => other,
                };
                match char::from_u32(scalar) {
                    Some(c) => c,
                    None => return invalid("invalid escape in a string"),
                }
            }
            _ => return invalid("invalid escape in a string"),
        })
    }

    fn hex4(&mut self) -> Res<u32> {
        let mut value = 0u32;
        for _ in 0..4 {
            let digit = match self.peek() {
                Some(b @ b'0'..=b'9') => (b - b'0') as u32,
                Some(b @ b'a'..=b'f') => (b - b'a') as u32 + 10,
                Some(b @ b'A'..=b'F') => (b - b'A') as u32 + 10,
                _ => return invalid("invalid escape in a string"),
            };
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(text: &str) -> Option<ErrorKind> {
        parse_json(text.as_bytes(), 8).err().map(|e| e.kind)
    }

    #[test]
    fn accepts_plain_json() {
        let value = parse_json(br#" {"b": [1, 2.5, "x\n\u00e9\ud83d\ude00"], "a": null} "#, 8).unwrap();
        assert_eq!(value.to_json(), "{\"a\":null,\"b\":[1,2.5,\"x\\n\u{e9}\u{1F600}\"]}");
    }

    #[test]
    fn rejects_what_the_profile_forbids() {
        let bad = [
            r#"{"a":1,"a":2}"#,
            r#"{"a":1,"\u0061":2}"#,
            r#"["\ud800"]"#,
            r#"["\udc00\ud800"]"#,
            r#"["\ud800x"]"#,
            "[1,]",
            "[1] 2",
            "// c\n1",
            "NaN",
            "Infinity",
            "-Infinity",
            "01",
            "1e999",
            "9007199254740992",
            "'a'",
            "\"a\tb\"",
            "\u{feff}1",
            "",
            "[",
            "{\"a\"}",
            "tru",
            "+1",
            "0x1",
            ".5",
        ];
        for text in bad {
            assert_eq!(kind(text), Some(ErrorKind::InvalidJson), "{text}");
        }
        assert_eq!(
            parse_json(&[b'"', 0xff, b'"'], 8).err().map(|e| e.kind),
            Some(ErrorKind::InvalidJson)
        );
    }

    #[test]
    fn bounds_nesting() {
        assert_eq!(kind("[[[[[[[[1]]]]]]]]"), None);
        assert_eq!(kind("[[[[[[[[[1]]]]]]]]]"), Some(ErrorKind::DepthLimitExceeded));
        // The first violation from the left decides.
        assert_eq!(kind("[[[[[[[[[1]]]]]]]]],"), Some(ErrorKind::DepthLimitExceeded));
        assert_eq!(kind("[1,,[[[[[[[[[1]]]]]]]]]]"), Some(ErrorKind::InvalidJson));
    }
}

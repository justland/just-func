//! Data: the values that cross the boundary between a host and a run.
//!
//! `Data` is what JSON can carry under the parsing profile. It is the type of
//! parsed documents, of arguments a host passes in, of host function arguments
//! and results, and of the result of a run. It cannot hold a function.

use std::collections::BTreeMap;

use crate::number::{format_number, MAX_SAFE_INTEGER};

/// A JSON value. Object keys are ordered by code point, the order of the language.
#[derive(Debug, Clone, PartialEq)]
pub enum Data {
    Null,
    Bool(bool),
    /// Finite and never negative zero inside a run. A host that passes NaN or an
    /// infinity gets `host-failure`.
    Number(f64),
    String(String),
    List(Vec<Data>),
    Object(BTreeMap<String, Data>),
}

impl Data {
    /// The JSON text of the value: no whitespace, keys in order, numbers as in
    /// spec/semantics.md §2.4. The text is always accepted by the parsing
    /// profile and reads back as the same value.
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out);
        out
    }

    fn write_json(&self, out: &mut String) {
        match self {
            Data::Null => out.push_str("null"),
            Data::Bool(true) => out.push_str("true"),
            Data::Bool(false) => out.push_str("false"),
            Data::Number(n) => {
                if n.is_finite() {
                    let text = format_number(*n);
                    // A whole number above 2^53 - 1 written with digits alone would be
                    // rejected when read back (parsing rule P7), so it gets a fraction.
                    let digits_only = !text.bytes().any(|b| matches!(b, b'.' | b'e'));
                    out.push_str(&text);
                    if digits_only && n.abs() > MAX_SAFE_INTEGER {
                        out.push_str(".0");
                    }
                } else {
                    out.push_str("null");
                }
            }
            Data::String(s) => write_string(s, out),
            Data::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_json(out);
                }
                out.push(']');
            }
            Data::Object(entries) => {
                out.push('{');
                for (i, (key, value)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_string(key, out);
                    out.push(':');
                    value.write_json(out);
                }
                out.push('}');
            }
        }
    }
}

/// Drops data without recursion. Data a host hands over can be nested far
/// deeper than a run allows, and dropping it the ordinary way would use one
/// native stack frame per level.
pub(crate) fn release(data: Data) {
    let mut pending = vec![data];
    while let Some(item) = pending.pop() {
        match item {
            Data::List(items) => pending.extend(items),
            Data::Object(entries) => pending.extend(entries.into_values()),
            _ => {}
        }
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

impl From<bool> for Data {
    fn from(value: bool) -> Data {
        Data::Bool(value)
    }
}

impl From<f64> for Data {
    fn from(value: f64) -> Data {
        Data::Number(value)
    }
}

impl From<&str> for Data {
    fn from(value: &str) -> Data {
        Data::String(value.to_string())
    }
}

impl From<String> for Data {
    fn from(value: String) -> Data {
        Data::String(value)
    }
}

impl From<Vec<Data>> for Data {
    fn from(value: Vec<Data>) -> Data {
        Data::List(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse_json;

    #[test]
    fn json_text_reads_back() {
        let values = [
            0.0,
            1.0,
            -1.5,
            9007199254740991.0,
            9007199254740992.0,
            1e20,
            123456789012345680000.0,
            1e21,
            1e300,
            5e-324,
            -1e16,
        ];
        for value in values {
            let text = Data::Number(value).to_json();
            assert_eq!(parse_json(text.as_bytes(), 8), Ok(Data::Number(value)), "{text}");
        }
        assert_eq!(Data::Number(1e20).to_json(), "100000000000000000000.0");
        assert_eq!(Data::Number(9007199254740991.0).to_json(), "9007199254740991");
        assert_eq!(Data::from("a\"b\\c\n\u{1}é").to_json(), "\"a\\\"b\\\\c\\n\\u0001é\"");
    }
}

//! Names: identifiers, qualified names, operators, keywords and reserved words
//! (spec/grammar.md §5).

/// Strings that select a form in first position and are never names.
pub(crate) const KEYWORDS: [&str; 13] = [
    "just-func",
    "use",
    "def",
    "export",
    "quote",
    "$",
    "if",
    "cond",
    "and",
    "or",
    "let",
    "do",
    "fn",
];

/// Identifiers kept for later versions.
pub(crate) const RESERVED: [&str; 36] = [
    "any",
    "apply",
    "boolean",
    "catch",
    "class",
    "const",
    "declare",
    "doc",
    "eval",
    "false",
    "for",
    "function",
    "impl",
    "import",
    "integer",
    "interface",
    "lambda",
    "loop",
    "macro",
    "match",
    "module",
    "null",
    "number",
    "object",
    "partial",
    "pub",
    "ratio",
    "recur",
    "set",
    "string",
    "take",
    "throw",
    "true",
    "try",
    "type",
    "while",
];

pub(crate) const OPERATORS: [&str; 10] = ["+", "-", "*", "/", "==", "!=", "<", "<=", ">", ">="];

pub(crate) fn is_keyword(s: &str) -> bool {
    KEYWORDS.contains(&s)
}

pub(crate) fn is_reserved(s: &str) -> bool {
    RESERVED.contains(&s)
}

/// `identifier := lower (lower | digit)* ("-" (lower | digit)+)*`
pub(crate) fn is_identifier(s: &str) -> bool {
    let bytes = s.as_bytes();
    if !matches!(bytes.first(), Some(b'a'..=b'z')) {
        return false;
    }
    let mut previous_hyphen = false;
    for &b in &bytes[1..] {
        match b {
            b'a'..=b'z' | b'0'..=b'9' => previous_hyphen = false,
            b'-' if !previous_hyphen => previous_hyphen = true,
            _ => return false,
        }
    }
    !previous_hyphen
}

/// `qualified := identifier ("/" identifier)+`
pub(crate) fn is_qualified(s: &str) -> bool {
    let mut segments = 0;
    for segment in s.split('/') {
        if !is_identifier(segment) {
            return false;
        }
        segments += 1;
    }
    segments >= 2
}

pub(crate) fn is_operator(s: &str) -> bool {
    OPERATORS.contains(&s)
}

/// `name := identifier | qualified | operator`
pub(crate) fn is_name(s: &str) -> bool {
    is_identifier(s) || is_qualified(s) || is_operator(s)
}

/// The segment of a qualified name before its first `/`.
pub(crate) fn first_segment(s: &str) -> &str {
    s.split('/').next().unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers() {
        for good in ["x", "n2", "hello-world", "a-1", "fizz-buzz-word"] {
            assert!(is_identifier(good), "{good}");
        }
        for bad in [
            "",
            "X",
            "Upper",
            "a_b",
            "-a",
            "a-",
            "a--b",
            "1a",
            "a b",
            "a.b",
            "__proto__",
            "a/b",
            "é",
            "$x",
        ] {
            assert!(!is_identifier(bad), "{bad}");
        }
    }

    #[test]
    fn qualified_names() {
        for good in ["a/b", "log/info", "a/b/c", "param/get"] {
            assert!(is_qualified(good), "{good}");
        }
        for bad in ["a", "/a", "a/", "a//b", "a/B", "/"] {
            assert!(!is_qualified(bad), "{bad}");
        }
        assert!(is_name("/"));
        assert!(!is_name("==="));
        assert!(!is_name("%"));
    }
}

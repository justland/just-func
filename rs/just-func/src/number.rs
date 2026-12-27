//! The number model: finite binary64, no negative zero (spec/semantics.md §2.1, §2.4).

/// 2^53 - 1, the largest magnitude of an integer.
pub(crate) const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// Folds negative zero into zero.
pub(crate) fn norm(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x
    }
}

/// Whether a number is an integer of the language.
pub(crate) fn is_integer(x: f64) -> bool {
    x.fract() == 0.0 && x.abs() <= MAX_SAFE_INTEGER
}

/// Returns the end of the JSON number token that starts at `start`, if there is one.
pub(crate) fn scan_number(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    match bytes.get(i) {
        Some(b'0') => i += 1,
        Some(b'1'..=b'9') => {
            while matches!(bytes.get(i), Some(b'0'..=b'9')) {
                i += 1;
            }
        }
        _ => return None,
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        if !matches!(bytes.get(i), Some(b'0'..=b'9')) {
            return None;
        }
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(bytes.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if !matches!(bytes.get(i), Some(b'0'..=b'9')) {
            return None;
        }
        while matches!(bytes.get(i), Some(b'0'..=b'9')) {
            i += 1;
        }
    }
    Some(i)
}

/// Converts a token already known to match the JSON number grammar (rules P6 to P8).
pub(crate) fn convert_number(token: &str) -> Option<f64> {
    let integer_syntax = !token.bytes().any(|b| matches!(b, b'.' | b'e' | b'E'));
    if integer_syntax {
        let digits = token.strip_prefix('-').unwrap_or(token);
        // 2^53 - 1 has 16 digits, and the grammar allows no leading zeros.
        if digits.len() > 16 {
            return None;
        }
        let magnitude: u64 = digits.parse().ok()?;
        if magnitude > 9_007_199_254_740_991 {
            return None;
        }
    }
    // `str::parse::<f64>` rounds correctly (to nearest, ties to even) for any length.
    let value: f64 = token.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(norm(value))
}

/// The number a whole string denotes, for `to-number`.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    let end = scan_number(text.as_bytes(), 0)?;
    if end != text.len() {
        return None;
    }
    convert_number(text)
}

/// Splits `d.ddde±x` into its digits and its exponent.
fn split_exponent_form(text: &str) -> (String, i32) {
    let (mantissa, exponent) = text.split_once('e').expect("exponent form always has an exponent");
    let digits = mantissa.chars().filter(|c| *c != '.').collect();
    (digits, exponent.parse().expect("exponent is an integer"))
}

/// The digits `d1…dk` and the exponent `e` of §2.4, for a positive number
/// equal to `d1.d2…dk × 10^e`: the fewest digits that convert back to `x`,
/// the closest such, and of two equally close the one ending in an even digit.
fn shortest_digits(x: f64) -> (String, i32) {
    // `{:e}` gives the fewest digits that round-trip, and the closest such.
    let (digits, exponent) = split_exponent_form(&format!("{:e}", x));
    let k = digits.len();
    // What is left to decide is a tie: `x` lying exactly half way between two
    // candidates of `k` digits, where implementations differ (Rust takes the
    // upper one). Then `x` is itself a decimal of `k + 1` digits, which a
    // binary64 value with fewer than 16 shortest digits never is.
    if k < 16 {
        return (digits, exponent);
    }
    // With this precision the digits are exact: no binary64 value has more
    // than 767 significant decimal digits.
    let (exact, _) = split_exponent_form(&format!("{:.800e}", x));
    let exact = exact.trim_end_matches('0');
    if exact.len() != k + 1 || !exact.ends_with('5') {
        return (digits, exponent);
    }
    let lower = &exact[..k];
    let last = lower.as_bytes()[k - 1];
    let even = if (last - b'0') % 2 == 0 {
        lower.to_string()
    } else if last == b'9' {
        // The upper candidate would end in 0, so it would not have `k` digits.
        return (digits, exponent);
    } else {
        let mut upper = lower.as_bytes().to_vec();
        upper[k - 1] = last + 1;
        String::from_utf8(upper).expect("digits are ASCII")
    };
    // It is a tie only if both candidates convert back to `x`. One of them is
    // `digits`; check the other.
    if even == digits {
        return (digits, exponent);
    }
    let candidate = format!("{}.{}e{}", &even[..1], &even[1..], exponent);
    match candidate.parse::<f64>() {
        Ok(value) if value == x => (even, exponent),
        _ => (digits, exponent),
    }
}

/// Writes a number as text (§2.4, the algorithm of ECMAScript `Number::toString`).
pub(crate) fn format_number(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if x < 0.0 {
        let mut out = String::from("-");
        out.push_str(&format_number(-x));
        return out;
    }
    let (digits, exponent) = shortest_digits(x);
    let k = digits.len() as i32;
    let n = exponent + 1;

    let mut out = String::new();
    if k <= n && n <= 21 {
        out.push_str(&digits);
        for _ in 0..(n - k) {
            out.push('0');
        }
    } else if 0 < n && n <= 21 {
        out.push_str(&digits[..n as usize]);
        out.push('.');
        out.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        for _ in 0..(-n) {
            out.push('0');
        }
        out.push_str(&digits);
    } else {
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if n - 1 < 0 { '-' } else { '+' });
        out.push_str(&(n - 1).abs().to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // The literals below with 18 or 19 digits are exact binary64 values. The
    // lint would shorten them with the very tie rule this test guards against.
    #[test]
    #[allow(clippy::excessive_precision)]
    fn formats_like_ecmascript() {
        let cases: &[(f64, &str)] = &[
            (0.0, "0"),
            (1.0, "1"),
            (-1.5, "-1.5"),
            (100.0, "100"),
            (0.1, "0.1"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e21, "1e+21"),
            (1e20, "100000000000000000000"),
            (123456789012345680000.0, "123456789012345680000"),
            (1.5e22, "1.5e+22"),
            (0.000001, "0.000001"),
            (0.0000001, "1e-7"),
            (1.25e-7, "1.25e-7"),
            (5e-324, "5e-324"),
            (1.7976931348623157e308, "1.7976931348623157e+308"),
            (9007199254740991.0, "9007199254740991"),
            (4.166666666666667, "4.166666666666667"),
            // Exactly half way between two candidates of 17 digits: the even one.
            (1125899906842624.25, "1125899906842624.2"),
            (1125899906842624.75, "1125899906842624.8"),
            (1125899906842625.25, "1125899906842625.2"),
            (1125899906842625.75, "1125899906842625.8"),
            (562949953421312.125, "562949953421312.1"),
            (562949953421312.375, "562949953421312.4"),
            (-1125899906842624.25, "-1125899906842624.2"),
            // 17 digits and exact, not a tie.
            (2251799813685248.5, "2251799813685248.5"),
            (4503599627370497.0, "4503599627370497"),
        ];
        for (value, text) in cases {
            assert_eq!(format_number(*value), *text);
        }
    }

    #[test]
    fn converts_tokens() {
        assert_eq!(parse_number("1"), Some(1.0));
        assert_eq!(parse_number("-0"), Some(0.0));
        assert!(parse_number("-0").unwrap().is_sign_positive());
        assert_eq!(parse_number("1e3"), Some(1000.0));
        assert_eq!(parse_number("9007199254740991"), Some(9007199254740991.0));
        assert_eq!(parse_number("9007199254740992"), None);
        assert_eq!(parse_number("9007199254740993.0"), Some(9007199254740992.0));
        assert_eq!(parse_number("1e400"), None);
        assert_eq!(parse_number("01"), None);
        assert_eq!(parse_number("+1"), None);
        assert_eq!(parse_number(" 1"), None);
        assert_eq!(parse_number("1."), None);
        assert_eq!(parse_number(".5"), None);
        assert_eq!(parse_number("0x10"), None);
        assert_eq!(parse_number(""), None);
    }
}

//! Small string and number helpers: how the file format reads white space and numbers, and how it
//! writes numbers.

/// White space in a file: Unicode white space, plus the four ASCII "information separators".
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Without white space at either end.
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// A letter, for TeX control words.
pub fn is_alpha(c: char) -> bool {
    c.is_alphabetic()
}

/// `s.get(a..b)`, or "" where that isn't a valid slice.  Positions in this crate are byte
/// offsets at ASCII characters, which are always char boundaries.
pub fn slice(s: &str, a: usize, b: usize) -> &str {
    s.get(a..b.min(s.len())).unwrap_or("")
}

/// `s.get(a..)`, or "".
pub fn from(s: &str, a: usize) -> &str {
    s.get(a.min(s.len())..).unwrap_or("")
}

/// A number as files write it: at most three decimals, no trailing zeros, "-0" as "0".
pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return special(v);
    }
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() { "0".to_string() } else { s.to_string() }
}

/// A number with six significant digits, no trailing zeros, scientific notation for exponents below
/// -4 or from 6 on.
pub fn fmt_g(v: f64) -> String {
    if !v.is_finite() {
        return special(v);
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    let sci = format!("{v:.5e}"); // d.ddddde<exp>
    let (mantissa, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if !(-4..6).contains(&exp) {
        let m = mantissa.trim_end_matches('0').trim_end_matches('.');
        let sign = if exp < 0 { '-' } else { '+' };
        return format!("{m}e{sign}{:02}", exp.abs());
    }
    let decimals = usize::try_from(5 - exp).unwrap_or(0);
    let s = format!("{v:.decimals$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

fn special(v: f64) -> String {
    if v.is_nan() {
        "nan".into()
    } else if v > 0.0 {
        "inf".into()
    } else {
        "-inf".into()
    }
}

/// A plain decimal number as diagram files write it (`1.5`, `-2`, `1.`, `1e-07`), finite; `None` otherwise.
pub fn parse_float(s: &str) -> Option<f64> {
    let t = strip(s);
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    // digits, a point, an exponent (`1e-07`, as `fmt_g` writes tiny numbers): no `inf`, `nan` or `_`
    if body.is_empty()
        || !body.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
    {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A number, or a message that names the text.
pub fn number(s: &str) -> Result<f64, String> {
    parse_float(s).ok_or_else(|| format!("'{}' is not a number", strip(s)))
}

/// A whole number, or a message that names the text.
pub fn integer(s: &str) -> Result<i64, String> {
    let t = strip(s);
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let ok = !body.is_empty() && body.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| t.parse::<i64>().ok()).flatten().ok_or_else(|| format!("'{t}' is not a whole number"))
}

/// `v` rounded to `digits` decimals (halves away from zero).
pub fn round_to(v: f64, digits: i32) -> f64 {
    if !v.is_finite() {
        return v;
    }
    let f = 10f64.powi(digits);
    let r = (v * f).round() / f;
    if r == 0.0 { 0.0 } else { r }
}

/// A digit's value (ASCII digits only).
pub fn digit(c: char) -> Option<u32> {
    c.to_digit(10)
}

/// All capitals: at least one cased character, and no lowercase one.
pub fn is_all_caps(s: &str) -> bool {
    s.chars().any(|c| c.is_uppercase()) && !s.chars().any(|c| c.is_lowercase())
}

/// The first character in upper case.
pub fn cap_first(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_uppercase().chain(ch).collect(),
        None => String::new(),
    }
}

/// The first character in lower case.
pub fn lower_first(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(c) => c.to_lowercase().chain(ch).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_files_write_them() {
        assert_eq!(fmt_num(2.0), "2");
        assert_eq!(fmt_num(2.5), "2.5");
        assert_eq!(fmt_num(-0.0), "0");
        assert_eq!(fmt_num(-0.0001), "0");
        assert_eq!(fmt_g(1.5), "1.5");
        assert_eq!(fmt_g(1e-7), "1e-07");
        assert_eq!(fmt_g(123456789.0), "1.23457e+08");
        assert_eq!(fmt_g(-2.0), "-2");
        assert_eq!(round_to(2.6751, 2), 2.68);
        assert_eq!(round_to(-1.0005, 3), -1.001);
        assert_eq!(round_to(9.9996, 3), 10.0);
        assert_eq!(round_to(-0.0001, 3), 0.0);
    }

    #[test]
    fn messages() {
        assert_eq!(number("x").unwrap_err(), "'x' is not a number");
        assert_eq!(integer(" 2 "), Ok(2));
        assert_eq!(integer("2.0").unwrap_err(), "'2.0' is not a whole number");
        assert_eq!(number("inf").ok(), None);
        assert_eq!(number("nan").ok(), None);
    }

    #[test]
    fn strip_and_floats() {
        assert_eq!(strip(" \u{1c}a b\t"), "a b");
        assert_eq!(parse_float(" 1.5 "), Some(1.5));
        assert_eq!(parse_float("1."), Some(1.0));
        assert_eq!(parse_float("x"), None);
    }
}

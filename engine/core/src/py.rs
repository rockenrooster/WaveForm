//! Python's own ways with numbers and text, where a message, a file or a decision rests on them.

use serde_json::Value;

pub use crate::analysis::beats::py_mod as modulo;

/// round(x, digits): correctly rounded on the exact value, halves to even.
pub fn round_to(x: f64, digits: usize) -> f64 {
    if !x.is_finite() {
        return x;
    }
    format!("{x:.digits$}").parse().unwrap_or(x)
}

/// repr(float): the shortest digits that read back the same, with a point or an exponent as Python writes them.
pub fn float(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let s = format!("{x:e}");
    let (digits, exp) = s.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    if (-4..16).contains(&exp) {
        let plain = format!("{x}");
        return if plain.contains('.') { plain } else { plain + ".0" };
    }
    format!("{digits}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
}

/// f"{x:g}": six significant digits, no trailing zeros.
pub fn general(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let s = format!("{x:.5e}");
    let (digits, exp) = s.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let trim = |s: &str| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_owned() } else { s.to_owned() };
    if (-4..6).contains(&exp) {
        return trim(&format!("{x:.*}", (5 - exp).max(0) as usize));
    }
    format!("{}e{}{:02}", trim(digits), if exp < 0 { '-' } else { '+' }, exp.abs())
}

/// repr(str): in single quotes, unless it has one and no double quote.
pub fn text(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::from(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// str(value) of what json.loads gave (repr inside a list or a dict).
pub fn show(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        v => repr(v),
    }
}

/// repr(value) of what json.loads gave.
pub fn repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        Value::Number(n) if n.is_f64() => float(n.as_f64().unwrap()),
        Value::Number(n) => n.to_string(),
        Value::String(s) => text(s),
        Value::Array(a) => format!("[{}]", a.iter().map(repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}: {}", text(k), repr(v))).collect::<Vec<_>>().join(", ")),
    }
}

/// Python's str.isspace() of one character.
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{1c}'..='\u{1f}')
}

/// str.strip()
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// str.split(): the words between runs of white space.
pub fn split(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|w| !w.is_empty())
}

/// str.splitlines(): \r\n is one end of a line, and Python knows more of them than \n.
pub fn lines(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if !matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' | '\u{85}' | '\u{2028}' | '\u{2029}') {
            continue;
        }
        out.push(&s[start..i]);
        start = i + c.len_utf8();
        if c == '\r' && it.peek().is_some_and(|&(_, n)| n == '\n') {
            it.next();
            start += 1;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// float(text): white space round it allowed, and "_" between digits.
pub fn to_float(s: &str) -> Option<f64> {
    let s = strip(s);
    let b = s.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c == b'_' && !(i > 0 && b[i - 1].is_ascii_digit() && b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            return None;
        }
    }
    s.replace('_', "").parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_python_writes_them() {
        for (x, s) in [
            (1.0, "1.0"),
            (0.1, "0.1"),
            (1e16, "1e+16"),
            (123456789012345680.0, "1.2345678901234568e+17"),
            (1e15, "1000000000000000.0"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (-0.0, "-0.0"),
            (2.5e-7, "2.5e-07"),
            (1e100, "1e+100"),
        ] {
            assert_eq!(float(x), s);
        }
        for (x, s) in [
            (-180.0, "-180"),
            (0.0, "0"),
            (2.0, "2"),
            (0.5, "0.5"),
            (1234567.0, "1.23457e+06"),
            (0.00001, "1e-05"),
            (100000.0, "100000"),
            (0.1234567, "0.123457"),
        ] {
            assert_eq!(general(x), s);
        }
        assert_eq!((round_to(2.675, 2), round_to(0.0625, 3), round_to(0.1875, 3), round_to(1.0005, 3)), (2.67, 0.062, 0.188, 1.0));
        assert_eq!((modulo(-0.25, 1.0), modulo(5.5, 2.0), modulo(-3.0, 1.0)), (0.75, 1.5, 0.0));
    }

    #[test]
    fn text_as_python_handles_it() {
        assert_eq!((text("a"), text("it's"), text("it's \"x\"")), ("'a'".into(), "\"it's\"".into(), "'it\\'s \"x\"'".into()));
        assert_eq!(lines("a\r\nb\n\nc\u{2028}d"), ["a", "b", "", "c", "d"]);
        assert_eq!(lines("a\n"), ["a"]);
        assert_eq!((to_float(" +250 "), to_float("1_000"), to_float("_1"), to_float("x")), (Some(250.0), Some(1000.0), None, None));
        assert_eq!(repr(&serde_json::json!({"a": [1, 2.0, null, true]})), "{'a': [1, 2.0, None, True]}");
    }
}

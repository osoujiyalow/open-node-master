//! Shared scanner for the extended conversion profiles. Tokens retain their
//! source spelling. Never flatten a Python suite or inspect a string as code.
use crate::Language;
use onm_core::Diagnostic;

fn start(c: char) -> bool {
    c.is_ascii_alphabetic()
        || matches!(c,'_'|'々'|'〇'|'ぁ'..='ゖ'|'ゝ'..='ゟ'|'ァ'..='ヺ'|'ー'..='ヿ'|'㐀'..='䶿'|'一'..='鿿')
}
fn part(c: char) -> bool {
    start(c) || c.is_ascii_digit()
}
const MARKERS: [&str; 3] = ["NEWLINE", "INDENT", "DEDENT"];

pub(crate) fn identifier(raw: &str, lang: Language) -> bool {
    let reserved = match lang {
        Language::Python => {
            "False None True and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield __debug__ print range sum len int bool str float tuple list"
        }
        Language::Rust => {
            "_ as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final gen macro override priv try typeof unsized virtual yield"
        }
    };
    raw.starts_with(start)
        && raw.chars().all(part)
        && !MARKERS.contains(&raw)
        && !reserved.split_whitespace().any(|s| s == raw)
}

fn err() -> Diagnostic {
    Diagnostic::new("UNSUPPORTED", "1:1")
}

pub(crate) fn string(raw: &str, lang: Language) -> Result<String, Diagnostic> {
    let mut chars = raw.chars();
    let q = chars.next().ok_or_else(err)?;
    if !(q == '"' || q == '\'' && lang == Language::Python) || chars.next_back() != Some(q) {
        return Err(err());
    }
    let mut out = String::new();
    while let Some(c) = chars.next() {
        if c == q || c.is_control() {
            return Err(err());
        }
        if c == '\\' {
            out.push(match chars.next() {
                Some('n') => '\n',
                Some('r') => '\r',
                Some('t') => '\t',
                Some(x @ ('\\' | '"' | '\'')) => x,
                _ => return Err(err()),
            })
        } else {
            out.push(c)
        }
    }
    Ok(out)
}

pub(crate) fn quote(value: &str, _lang: Language) -> Result<String, Diagnostic> {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ if c.is_control() => return Err(err()),
            _ => out.push(c),
        }
    }
    out.push('"');
    Ok(out)
}

fn number(s: &str) -> Result<usize, Diagnostic> {
    let b = s.as_bytes();
    let mut i = 0;
    while b.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1
    }
    if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1
        }
        let first = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1
        }
        if i == first {
            return Err(err());
        }
    }
    if s[i..].starts_with(start) {
        return Err(err());
    }
    Ok(i)
}

fn token(s: &str, lang: Language) -> Result<usize, Diagnostic> {
    let first = s.chars().next().ok_or_else(err)?;
    if start(first) {
        let len = s.find(|c| !part(c)).unwrap_or(s.len());
        if MARKERS.contains(&&s[..len]) {
            return Err(err());
        }
        return Ok(len);
    }
    if first.is_ascii_digit() {
        return number(s);
    }
    if matches!(first, '"' | '\'') {
        let mut escaped = false;
        for (i, c) in s.char_indices().skip(1) {
            if escaped {
                escaped = false
            } else if c == '\\' {
                escaped = true
            } else if c == first {
                string(&s[..=i], lang)?;
                return Ok(i + 1);
            }
        }
        return Err(err());
    }
    for op in [
        "->", "=>", "==", "!=", "+=", "-=", "<=", ">=", "..", "::", "**", "//",
    ] {
        if s.starts_with(op) {
            return Ok(op.len());
        }
    }
    if "(){}[]:;,+-*/=<>.!&".contains(first) && !s.starts_with("/*") {
        Ok(1)
    } else {
        Err(err())
    }
}

pub(crate) fn lex(src: &str, lang: Language) -> Result<Vec<String>, Diagnostic> {
    let py = lang == Language::Python;
    let mut out = vec![];
    let mut levels = vec![0];
    let comment = if py { "#" } else { "//" };
    for (line, raw) in src.lines().enumerate() {
        let loc = |code, col| Diagnostic::new(code, &format!("{}:{col}", line + 1));
        let mut rest = raw.trim_start_matches([' ', '\t']);
        if rest.is_empty() || rest.starts_with(comment) {
            continue;
        }
        let spaces = raw.len() - rest.len();
        if py {
            if raw[..spaces].contains('\t') {
                return Err(loc("SYNTAX", 1));
            }
            if spaces > *levels.last().unwrap() {
                if levels.len() >= 32 {
                    return Err(loc("LIMIT", 1));
                }
                levels.push(spaces);
                out.push("INDENT".into());
            } else {
                while spaces < *levels.last().unwrap() {
                    levels.pop();
                    out.push("DEDENT".into());
                }
                if spaces != *levels.last().unwrap() {
                    return Err(loc("SYNTAX", spaces + 1));
                }
            }
        }
        let mut col = spaces + 1;
        while !rest.is_empty() && !rest.starts_with(comment) {
            if out.len() >= 16384 {
                return Err(loc("LIMIT", col));
            }
            let size = token(rest, lang).map_err(|e| loc(e.code, col))?;
            out.push(rest[..size].into());
            let next = rest[size..].trim_start_matches([' ', '\t']);
            col += rest[..size].chars().count() + rest.len() - size - next.len();
            rest = next;
        }
        if py {
            out.push("NEWLINE".into())
        }
    }
    for _ in 1..levels.len() {
        out.push("DEDENT".into())
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::*;
    #[test]
    fn suites_and_strings() {
        assert_eq!(
            lex("if x == '測定#1': # msg\n  return 2.0e-2\n\nnext", Python).unwrap(),
            [
                "if",
                "x",
                "==",
                "'測定#1'",
                ":",
                "NEWLINE",
                "INDENT",
                "return",
                "2.0e-2",
                "NEWLINE",
                "DEDENT",
                "next",
                "NEWLINE"
            ]
        );
        assert_eq!(
            lex("0..5 // ignored\n x::f()", Rust).unwrap(),
            ["0", "..", "5", "x", "::", "f", "(", ")"]
        );
        for lang in [Python, Rust] {
            let text = "測定\n\t\"\\😀終";
            assert_eq!(string(&quote(text, lang).unwrap(), lang).unwrap(), text);
            assert!(identifier("電圧2", lang));
            assert!(!identifier("return", lang));
        }
    }
    #[test]
    fn reject_ambiguous_tokens() {
        for s in [
            "NEWLINE",
            "a\n  b\n c",
            "\tx",
            "x = \"bad\\q\"",
            "x = '未完",
            "3e+",
            "x = 💡",
        ] {
            assert!(lex(s, Python).is_err(), "{s}")
        }
    }
}

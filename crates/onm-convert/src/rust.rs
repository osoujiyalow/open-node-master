//! A single, expression-only Rust function. Source is tokenized as data;
//! there is no macro expansion, name resolution outside the function or build.
use crate::{Expr, Function, Kind, Ty};
use onm_core::Diagnostic;
use std::collections::BTreeMap;

type Parsed<T> = Result<T, Diagnostic>;
const MAX_DEPTH: usize = 64;

#[derive(Clone, Copy)]
struct Token<'a> {
    text: &'a str,
    line: usize,
    col: usize,
}

impl Token<'_> {
    fn error(self, code: &'static str) -> Diagnostic {
        Diagnostic::new(code, &format!("{}:{}", self.line, self.col))
    }
    fn expr(self, kind: Kind) -> Expr {
        Expr {
            line: self.line,
            col: self.col,
            kind,
        }
    }
}

// Deliberate subset of Rust identifiers. Combining marks are rejected rather
// than treating a decomposed name as a different binding from its NFC form.
fn ident_start(c: char) -> bool {
    c.is_ascii_alphabetic()
        || matches!(c,
        '_' | '々' | '〇' | 'ぁ'..='ゖ' | 'ゝ'..='ゟ' |
        'ァ'..='ヺ' | 'ー'..='ヿ' | '㐀'..='䶿' | '一'..='鿿')
}

fn tokens(mut src: &str) -> Parsed<Vec<Token<'_>>> {
    let mut result: Vec<Token<'_>> = Vec::new();
    let (mut line, mut col) = (1, 1);
    loop {
        let token = Token {
            text: "",
            line,
            col,
        };
        if result.len() >= 16_384 {
            return Err(token.error("LIMIT"));
        }
        let Some(&first) = src.as_bytes().first() else {
            result.push(token);
            return Ok(result);
        };
        if first == b'\n' {
            line += 1;
            col = 1;
            src = &src[1..];
            continue;
        }
        if first.is_ascii_whitespace() {
            col += 1;
            src = &src[1..];
            continue;
        }
        if src.starts_with("//") {
            let len = src.find('\n').unwrap_or(src.len());
            col += src[..len].chars().count();
            src = &src[len..];
            continue;
        }
        if first == b'!' {
            let preceding = result.last().copied().unwrap_or(token);
            if preceding.text != "assert" {
                return Err(preceding.error("UNSUPPORTED"));
            }
        }
        let len = if src.starts_with(ident_start) {
            src.chars()
                .take_while(|&c| ident_start(c) || c.is_ascii_digit())
                .map(char::len_utf8)
                .sum()
        } else if first.is_ascii_digit() {
            let mut len = src.bytes().take_while(u8::is_ascii_digit).count();
            let bytes = src.as_bytes();
            // A trailing point in "2." is legal, but "2.method" and "2..4" are not decimals.
            if bytes.get(len) == Some(&b'.')
                && !src[len + 1..].starts_with(ident_start)
                && !src[len + 1..].starts_with('.')
            {
                len += 1;
                len += src[len..].bytes().take_while(u8::is_ascii_digit).count();
            }
            if matches!(bytes.get(len), Some(b'e' | b'E')) {
                len += 1;
                if matches!(bytes.get(len), Some(b'+' | b'-')) {
                    len += 1;
                }
                let digits = src[len..].bytes().take_while(u8::is_ascii_digit).count();
                if digits == 0 {
                    return Err(token.error("SYNTAX"));
                }
                len += digits;
            }
            if src[len..].starts_with(ident_start) {
                return Err(token.error("UNSUPPORTED"));
            }
            len
        } else if src.starts_with("->") {
            2
        } else if src.starts_with("\"overflow\"") {
            "\"overflow\"".len()
        } else if b"(){}:;,=+-*/>.!".contains(&first) && !src.starts_with("/*") {
            1
        } else {
            return Err(token.error("UNSUPPORTED"));
        };
        result.push(Token {
            text: &src[..len],
            ..token
        });
        col += src[..len].chars().count();
        src = &src[len..];
    }
}

struct Parser<'a> {
    rest: &'a [Token<'a>],
    bindings: BTreeMap<&'a str, Option<Ty>>,
}

impl<'a> Parser<'a> {
    // An empty token marks EOF. Never consume it.
    fn peek(&self) -> Token<'a> {
        self.rest[0]
    }
    fn eat(&mut self, text: &str) -> bool {
        if self.peek().text != text {
            return false;
        }
        self.rest = &self.rest[1..];
        true
    }
    fn expect(&mut self, text: &str) -> Parsed<()> {
        if !self.eat(text) {
            return Err(self.peek().error("SYNTAX"));
        }
        Ok(())
    }
    fn ident(&mut self) -> Parsed<&'a str> {
        let token = self.peek();
        let s = token.text;
        if !s.starts_with(ident_start) {
            return Err(token.error("SYNTAX"));
        }
        const RESERVED: &str = "_ as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final gen macro override priv try typeof unsized virtual yield";
        if RESERVED.split_whitespace().any(|w| w == s) {
            return Err(token.error("UNSUPPORTED"));
        }
        self.rest = &self.rest[1..];
        Ok(s)
    }
    fn ty(&mut self) -> Parsed<Ty> {
        let token = self.peek();
        match self.ident()? {
            "f64" => Ok(Ty::F64),
            "i32" => Ok(Ty::I32),
            "i8" => Ok(Ty::I8),
            "bool" => Ok(Ty::Bool),
            _ => Err(token.error("SOURCE_TYPE")),
        }
    }

    fn literal(&mut self, first: Token<'_>, negative: bool) -> Parsed<Expr> {
        let s = self.peek().text;
        if !s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
            return Err(first.error("UNSUPPORTED"));
        }
        self.rest = &self.rest[1..];
        let text = if negative {
            format!("-{s}")
        } else {
            s.to_owned()
        };
        let error = || first.error("SOURCE_TYPE");
        let kind = if s.contains(['.', 'e', 'E']) {
            let n = text.parse::<f64>().map_err(|_| error())?;
            if !n.is_finite() {
                return Err(error());
            }
            Kind::Num(n)
        } else {
            Kind::Int(text.parse().map_err(|_| error())?)
        };
        Ok(first.expr(kind))
    }

    // Support only the exact checked integer form emitted by ONM.
    fn checked(&mut self, receiver: &str, start: Token<'_>, depth: usize) -> Parsed<(Expr, usize)> {
        let method = self.peek();
        if !matches!(self.bindings.get(receiver), Some(Some(Ty::I8 | Ty::I32))) {
            return Err(method.error("UNSUPPORTED"));
        }
        let op = match self.ident()? {
            "checked_add" => '+',
            "checked_sub" => '-',
            "checked_mul" => '*',
            "checked_div" => '/',
            _ => return Err(method.error("UNSUPPORTED")),
        };
        self.expect("(")?;
        let (rhs, height) = self.expr(0, depth + 1)?;
        for part in [")", ".", "expect", "(", "\"overflow\"", ")"] {
            self.expect(part)?;
        }
        let lhs = start.expr(Kind::Var(receiver.to_owned()));
        Ok((
            method.expr(Kind::Binary(op, Box::new(lhs), Box::new(rhs))),
            height + 1,
        ))
    }

    // Bound recursive descent and the height of left-associative ASTs independently.
    fn expr(&mut self, min: u8, depth: usize) -> Parsed<(Expr, usize)> {
        let first = self.peek();
        if depth >= MAX_DEPTH {
            return Err(first.error("LIMIT"));
        }
        let (mut lhs, mut height) = if self.eat("(") {
            let value = self.expr(0, depth + 1)?;
            self.expect(")")?;
            value
        } else if self.eat("true") || self.eat("false") {
            (first.expr(Kind::Bool(first.text == "true")), 1)
        } else if self.eat("-") {
            (self.literal(first, true)?, 1)
        } else if first
            .text
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_digit)
        {
            (self.literal(first, false)?, 1)
        } else {
            let name = self.ident()?;
            if matches!(self.peek().text, "!" | "(") {
                return Err(first.error("UNSUPPORTED"));
            }
            if self.eat(".") {
                self.checked(name, first, depth)?
            } else {
                (first.expr(Kind::Var(name.to_owned())), 1)
            }
        };
        let mut comparison = false;
        loop {
            let token = self.peek();
            let precedence = match token.text {
                ">" => 1,
                "+" | "-" => 2,
                "*" | "/" => 3,
                _ => break,
            };
            if precedence < min {
                break;
            }
            if token.text == ">" {
                if comparison {
                    return Err(token.error("SYNTAX"));
                }
                comparison = true;
            }
            self.rest = &self.rest[1..];
            let (rhs, other) = self.expr(precedence + 1, depth + 1)?;
            height = height.max(other) + 1;
            if height > MAX_DEPTH {
                return Err(token.error("LIMIT"));
            }
            lhs = token.expr(Kind::Binary(
                token.text.as_bytes()[0] as char,
                Box::new(lhs),
                Box::new(rhs),
            ));
        }
        Ok((lhs, height))
    }

    fn function(&mut self) -> Parsed<Function> {
        self.eat("pub");
        if !self.eat("fn") {
            return Err(self.peek().error("UNSUPPORTED"));
        }
        let name = self.ident()?.to_owned();
        self.expect("(")?;
        let mut params = Vec::new();
        while !self.eat(")") {
            let at = self.peek();
            let param = self.ident()?;
            self.expect(":")?;
            let ty = self.ty()?;
            if self.bindings.insert(param, Some(ty)).is_some() {
                return Err(at.error("UNSUPPORTED"));
            }
            params.push((param.to_owned(), ty));
            if !self.eat(",") {
                self.expect(")")?;
                break;
            }
        }
        self.expect("->")?;
        let ret = Some(self.ty()?);
        self.expect("{")?;
        let mut bindings = Vec::new();
        while self.eat("let") {
            let at = self.peek();
            let var = self.ident()?;
            if self.bindings.contains_key(var) {
                return Err(at.error("UNSUPPORTED"));
            }
            let ty = if self.eat(":") {
                Some(self.ty()?)
            } else {
                None
            };
            self.expect("=")?;
            let value = self.expr(0, 0)?.0;
            self.expect(";")?;
            // Only the exporter's redundant finite-value check is representable.
            if self.peek().text == "assert" && self.rest[1].text == "!" {
                if ty != Some(Ty::F64) {
                    return Err(self.peek().error("UNSUPPORTED"));
                }
                for part in [
                    "assert",
                    "!",
                    "(",
                    var,
                    ".",
                    "is_finite",
                    "(",
                    ")",
                    ")",
                    ";",
                ] {
                    if !self.eat(part) {
                        return Err(self.peek().error("UNSUPPORTED"));
                    }
                }
            }
            self.bindings.insert(var, ty);
            bindings.push((var.to_owned(), ty, value));
        }
        let explicit = self.eat("return");
        let result = self.expr(0, 0)?.0;
        if explicit {
            self.eat(";");
        }
        self.expect("}")?;
        if !self.peek().text.is_empty() {
            return Err(self.peek().error("UNSUPPORTED"));
        }
        Ok(Function {
            name,
            params,
            ret,
            bindings,
            result,
        })
    }
}

pub fn parse(src: &str) -> Parsed<Function> {
    let tokens = tokens(src)?;
    Parser {
        rest: &tokens,
        bindings: BTreeMap::new(),
    }
    .function()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precedence_positions_and_explicit_return() {
        let f = parse("// 測定\npub fn high(x:f64, y:f64,) -> bool {\n  let z = x - y * -2.5e-1;\n  return z > (x + y) / 2.0;\n}").unwrap();
        assert_eq!(f.ret, Some(Ty::Bool));
        assert_eq!(f.params, [("x".into(), Ty::F64), ("y".into(), Ty::F64)]);
        let z = &f.bindings[0].2;
        assert_eq!((z.line, z.col), (3, 13));
        let Kind::Binary('-', _, rhs) = &z.kind else {
            panic!()
        };
        let Kind::Binary('*', _, factor) = &rhs.kind else {
            panic!()
        };
        assert_eq!(factor.kind, Kind::Num(-0.25));
        let Kind::Binary('>', _, rhs) = f.result.kind else {
            panic!()
        };
        let Kind::Binary('/', numerator, _) = rhs.kind else {
            panic!()
        };
        assert!(matches!(numerator.kind, Kind::Binary('+', ..)));
    }
    #[test]
    fn japanese_names_are_preserved_and_columns_count_scalars() {
        let src = "fn 温度変換(電圧_mV2: f64)->f64 {\n  let ほせい値 = 電圧_mV2 / 10.0;\n  let センサー値 = ほせい値 + 0.5;\n  センサー値\n}";
        let function = parse(src).unwrap();
        assert_eq!(function.name, "温度変換");
        assert_eq!(function.params[0].0, "電圧_mV2");
        assert_eq!(function.bindings[0].0, "ほせい値");
        assert_eq!(function.result.kind, Kind::Var("センサー値".into()));
        let graph = crate::import(src, crate::Language::Rust).unwrap();
        assert_eq!(graph.graph.nodes[0].label, "電圧_mV2");
        let err = parse("fn 測定(温度:f64)->f64 {\n  温度 + 💡\n}").unwrap_err();
        assert_eq!(err.node, "2:8");
        for invalid in ["1温度", "1.温度", "温度・結果", "か\u{3099}", "温度💡"] {
            assert!(parse(&format!("fn 測定()->f64{{{invalid}}}")).is_err());
        }
    }

    #[test]
    fn exported_checks_and_scalar_types() {
        let f = parse("fn gain(x:f64)->f64{let n:f64=x;assert!(n.is_finite());n * 1e-14}").unwrap();
        assert_eq!(f.bindings.len(), 1);
        let f = parse(
            r#"fn checked()->i8{let x:i8=-128;let y:i8=1;x.checked_add(y).expect("overflow")}"#,
        )
        .unwrap();
        assert_eq!(f.bindings[0].2.kind, Kind::Int(-128));
        assert!(matches!(f.result.kind, Kind::Binary('+', ..)));
        assert_eq!(
            parse("fn ok()->bool{true}").unwrap().result.kind,
            Kind::Bool(true)
        );
        assert_eq!(
            parse("fn min()->i32{-2147483648}").unwrap().result.kind,
            Kind::Int(-2147483648)
        );
    }
    #[test]
    fn rejects_unrepresentable_constructs_without_executing_them() {
        for src in [
            "fn bad()->bool{panic!()}",
            "fn bad(x:f64)->f64{let n:f64=x;assert!(x.is_finite());n}",
            "fn bad(x:f64)->f64{let n:f64=x;assert!(n > 0.0);n}",
            "fn bad(x:f64)->f64{let x=0.0;x}",
            "fn bad(x:i8,x:i8)->i8{x}",
            "fn bad()->f64{1e9999}",
            "fn bad(x:f64)->f64{x.abs()}",
            "fn bad()->bool{1>2>3}",
            "fn bad()->bool{true}fn hidden()->i8{1}",
            "fn bad()->bool{return true; false}",
            "fn bad()->f64{let mut v=1.0;v}",
            "fn bad()->f64{let x=2.0; assert",
            "fn bad()->i8{",
        ] {
            assert!(parse(src).is_err(), "{src}");
        }
        let d = parse("fn x()->i32 {\n  run!()\n}").unwrap_err();
        assert_eq!((d.code, d.node.as_str()), ("UNSUPPORTED", "2:3"));
    }
    #[test]
    fn emitted_scalar_functions_reimport_without_running_code() {
        use crate::{Language::Rust, emit, import};
        for src in [
            "fn gain(x:f64)->f64{x * 2. + 1e-14}",
            "fn offset()->i8{let a:i8=-8; a + 2}",
            "fn above(x:i32)->bool{x>0}",
        ] {
            let graph = import(src, Rust).unwrap();
            let emitted = emit(&graph, Rust).unwrap();
            let restored = import(&emitted, Rust).unwrap();
            assert_eq!(emit(&restored, Rust).unwrap(), emitted);
        }
    }

    #[test]
    fn bounds_parentheses_and_left_associative_chains() {
        for body in [
            format!("{}1{}", "(".repeat(128), ")".repeat(128)),
            format!("{}1", "1+".repeat(4096)),
        ] {
            assert_eq!(
                parse(&format!("fn f()->i32{{{body}}}")).unwrap_err().code,
                "LIMIT"
            );
        }
    }
}

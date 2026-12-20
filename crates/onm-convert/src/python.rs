//! A deliberately small, line-oriented Python grammar. Never import or run input.
use crate::{Expr, Function, Kind, Ty};
use onm_core::Diagnostic;
use std::collections::BTreeSet;

type Parsed<T> = Result<T, Diagnostic>;

#[derive(Clone, Copy)]
struct Line<'a> {
    rest: &'a str,
    line: usize,
    col: usize,
    operators: usize,
}

fn initial(c: char) -> bool {
    c.is_ascii_alphabetic()
        || matches!(c,
        '_' | '々' | 'ー' | 'ぁ'..='ゖ' | 'ァ'..='ヺ' | '㐀'..='䶿' | '一'..='鿿')
}

fn ident(c: char) -> bool {
    initial(c) || c.is_ascii_digit()
}

impl<'a> Line<'a> {
    fn error(&self, code: &'static str) -> Diagnostic {
        Diagnostic::new(code, &format!("{}:{}", self.line, self.col))
    }

    fn advance(&mut self, bytes: usize) {
        self.col += self.rest[..bytes].chars().count();
        self.rest = &self.rest[bytes..];
    }

    fn space(&mut self) {
        self.advance(self.rest.len() - self.rest.trim_start_matches([' ', '\t']).len());
    }

    fn eat(&mut self, token: &str) -> bool {
        if !self.rest.starts_with(token) {
            return false;
        }
        self.advance(token.len());
        self.space();
        true
    }

    fn word(&mut self, token: &str) -> bool {
        self.rest
            .strip_prefix(token)
            .is_some_and(|tail| !tail.starts_with(ident))
            && self.eat(token)
    }

    fn expect(&mut self, token: &str) -> Parsed<()> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(self.error("SYNTAX"))
        }
    }

    fn finish(&self) -> Parsed<()> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(self.error("UNSUPPORTED"))
        }
    }

    fn name(&mut self) -> Parsed<&'a str> {
        if !self.rest.starts_with(initial) {
            return Err(self.error("SYNTAX"));
        }
        let name = &self.rest[..self.rest.find(|c| !ident(c)).unwrap_or(self.rest.len())];
        const RESERVED: &[&str] = &[
            "False",
            "None",
            "True",
            "and",
            "as",
            "assert",
            "async",
            "await",
            "break",
            "class",
            "continue",
            "def",
            "del",
            "elif",
            "else",
            "except",
            "finally",
            "for",
            "from",
            "global",
            "if",
            "import",
            "in",
            "is",
            "lambda",
            "nonlocal",
            "not",
            "or",
            "pass",
            "raise",
            "return",
            "try",
            "while",
            "with",
            "yield",
            "__debug__",
            "print",
            "float",
            "int",
            "bool",
            "ArithmeticError",
        ];
        if RESERVED.contains(&name) {
            return Err(self.error("UNSUPPORTED"));
        }
        self.advance(name.len());
        self.space();
        Ok(name)
    }

    fn ty(&mut self) -> Parsed<Ty> {
        if self.word("float") {
            Ok(Ty::F64)
        } else if self.word("bool") {
            Ok(Ty::Bool)
        } else if self.word("int") {
            Ok(Ty::Int)
        } else {
            Err(self.error("SOURCE_TYPE"))
        }
    }

    fn digits(&mut self) -> usize {
        let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        self.advance(n);
        n
    }

    fn number(&mut self, negative: bool) -> Parsed<Kind> {
        let start = *self;
        let whole = self.digits();
        let fraction = self.rest.starts_with('.');
        if fraction {
            self.advance(1);
            if self.digits() == 0 && whole == 0 {
                return Err(start.error("SYNTAX"));
            }
        } else if whole == 0 {
            return Err(start.error("UNSUPPORTED"));
        }
        let exponent = self.rest.starts_with(['e', 'E']);
        if exponent {
            self.advance(1);
            if self.rest.starts_with(['-', '+']) {
                self.advance(1);
            }
            if self.digits() == 0 {
                return Err(self.error("SYNTAX"));
            }
        }
        let token = &start.rest[..start.rest.len() - self.rest.len()];
        self.space();
        if fraction || exponent {
            let value = token.parse::<f64>().map_err(|_| start.error("SYNTAX"))?;
            if !value.is_finite() {
                return Err(start.error("SOURCE_TYPE"));
            }
            return Ok(Kind::Num(if negative { -value } else { value }));
        }
        if token.starts_with('0') && token.bytes().any(|c| c != b'0') {
            return Err(start.error("SYNTAX"));
        }
        let value = token
            .parse::<i128>()
            .map_err(|_| start.error("INTEGER_RANGE"))?;
        let signed = if negative { -value } else { value };
        Ok(Kind::Int(
            i64::try_from(signed).map_err(|_| start.error("INTEGER_RANGE"))?,
        ))
    }

    fn expression(&mut self, minimum: u8, depth: usize) -> Parsed<Expr> {
        // Bound both nested parentheses and the height of left-associative ASTs.
        if depth > 48 {
            return Err(self.error("LIMIT"));
        }
        let (line, col) = (self.line, self.col);
        let mut left = if self.eat("(") {
            let inner = self.expression(0, depth + 1)?;
            self.expect(")")?;
            inner
        } else {
            let kind = if self.word("True") {
                Kind::Bool(true)
            } else if self.word("False") {
                Kind::Bool(false)
            } else if self.rest.starts_with(initial) {
                let id = self.name()?;
                if self.rest.starts_with('(') {
                    return Err(self.error("UNSUPPORTED"));
                }
                Kind::Var(id.to_owned())
            } else {
                let negative = self.eat("-");
                if self.rest.is_empty() {
                    return Err(self.error("SYNTAX"));
                }
                self.number(negative)?
            };
            Expr { line, col, kind }
        };
        let mut compared = false;
        while let Some(op) = self.rest.chars().next() {
            let prec = match op {
                '>' => 1,
                '+' | '-' => 2,
                '*' | '/' => 3,
                _ => break,
            };
            if prec < minimum {
                break;
            }
            if ["**", "//", ">="].iter().any(|s| self.rest.starts_with(s))
                || (op == '>' && compared)
            {
                return Err(self.error("UNSUPPORTED"));
            }
            compared |= op == '>';
            if self.operators >= 96 {
                return Err(self.error("LIMIT"));
            }
            self.operators += 1;
            let col = self.col;
            self.advance(1);
            self.space();
            let right = self.expression(prec + 1, depth + 1)?;
            left = Expr {
                line,
                col,
                kind: Kind::Binary(op, Box::new(left), Box::new(right)),
            };
        }
        Ok(left)
    }
}

pub fn parse(src: &str) -> Parsed<Function> {
    let mut names = BTreeSet::new();
    let mut name = "main".to_owned();
    let mut params = vec![];
    let mut ret = None;
    let mut bindings: Vec<(String, Option<Ty>, Expr)> = vec![];
    let mut result = None;
    let mut indent = None;
    let mut first = true;
    let mut guard_allowed = false;
    for (i, raw) in src.lines().enumerate() {
        let mut line = Line {
            rest: raw,
            line: i + 1,
            col: 1,
            operators: 0,
        };
        if let Some(index) = raw.find(['\0', '\r']) {
            line.advance(index);
            return Err(line.error("SYNTAX"));
        }
        line.rest = raw
            .split('#')
            .next()
            .unwrap_or_default()
            .trim_end_matches([' ', '\t']);
        if line.rest.is_empty() {
            continue;
        }
        let spaces = line.rest.len() - line.rest.trim_start_matches(' ').len();
        line.advance(spaces);
        if result.is_some() {
            return Err(line.error("UNSUPPORTED"));
        }
        if line.rest.starts_with('\t')
            || (ret.is_some() && spaces == 0)
            || (ret.is_none() && spaces != 0)
            || (ret.is_some() && *indent.get_or_insert(spaces) != spaces)
        {
            return Err(line.error("SYNTAX"));
        }
        if first && line.word("def") {
            first = false;
            name = line.name()?.to_owned();
            line.expect("(")?;
            while !line.eat(")") {
                let at = line;
                let id = line.name()?;
                if !names.insert(id) {
                    return Err(at.error("UNSUPPORTED"));
                }
                line.expect(":")?;
                let pos = line;
                let ty = line.ty()?;
                if ty == Ty::Int {
                    return Err(pos.error("SOURCE_TYPE"));
                }
                params.push((id.to_owned(), ty));
                if !line.eat(",") {
                    line.expect(")")?;
                    break;
                }
            }
            line.expect("->")?;
            ret = Some(line.ty()?);
            line.expect(":")?;
            if line.rest.is_empty() {
                continue;
            }
            if !line.word("return") {
                return Err(line.error("UNSUPPORTED"));
            }
            result = Some(line.expression(0, 0)?);
            line.finish()?;
            continue;
        }
        first = false;
        // Recognize only the exact finite check generated by the ONM emitter.
        // No arbitrary condition, call or exception statement is evaluated.
        if guard_allowed && line.rest.starts_with("if ") {
            let (id, ty, _) = bindings.last_mut().unwrap();
            let limit = "1.7976931348623157e308";
            if line.rest
                == format!(
                    "if not -{limit} <= {id} <= {limit}: raise ArithmeticError('NON_FINITE')"
                )
            {
                if ty.is_some_and(|t| t != Ty::F64) {
                    return Err(line.error("SOURCE_TYPE"));
                }
                *ty = Some(Ty::F64);
                guard_allowed = false;
                continue;
            }
        }
        guard_allowed = false;
        if ret.is_some() && line.word("return") {
            result = Some(line.expression(0, 0)?);
        } else if ret.is_none() && line.word("print") {
            line.expect("(")?;
            result = Some(line.expression(0, 0)?);
            line.expect(")")?;
        } else {
            let mut trial = line;
            if let Ok(id) = trial.name() {
                let ty = if trial.eat(":") {
                    Some(trial.ty()?)
                } else {
                    None
                };
                if trial.eat("=") {
                    if !names.insert(id) {
                        return Err(line.error("UNSUPPORTED"));
                    }
                    let expr = trial.expression(0, 0)?;
                    trial.finish()?;
                    bindings.push((id.to_owned(), ty, expr));
                    guard_allowed = true;
                    continue;
                }
            }
            if ret.is_some() {
                return Err(line.error("UNSUPPORTED"));
            }
            result = Some(line.expression(0, 0)?);
        }
        line.finish()?;
    }
    let result = result
        .ok_or_else(|| Diagnostic::new("SYNTAX", &format!("{}:1", src.lines().count() + 1)))?;
    Ok(Function {
        name,
        params,
        ret,
        bindings,
        result,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_identifiers_comments_and_precise_positions() {
        let source = "# 計算\r\ndef 換算(入力: float) -> float:\r\n    係数 = -2.5e-1  # 倍率\n    return 入力 * 係数 + 3";
        let f = parse(source).unwrap();
        assert_eq!(f.name, "換算");
        assert_eq!(f.params, [("入力".into(), Ty::F64)]);
        assert_eq!(f.bindings[0].2.kind, Kind::Num(-0.25));
        assert_eq!((f.result.line, f.result.col), (4, 20));
        let Kind::Binary('+', lhs, rhs) = f.result.kind else {
            panic!("addition expected")
        };
        assert!(matches!(lhs.kind, Kind::Binary('*', _, _)));
        assert_eq!(rhs.kind, Kind::Int(3));
        assert_eq!(
            parse("入力 = 2\nprint(入力 ** 2)").unwrap_err().node,
            "2:10"
        );
    }

    #[test]
    fn script_function_and_expression_forms() {
        let f = parse("x = .5\ny: float = (x + 3.) * -2\nprint(y > 0)").unwrap();
        assert_eq!(f.bindings[1].1, Some(Ty::F64));
        assert!(matches!(f.result.kind, Kind::Binary('>', _, _)));
        let f = parse("def ready(a: bool) -> bool: return a").unwrap();
        assert_eq!(f.ret, Some(Ty::Bool));
        assert_eq!(f.result.kind, Kind::Var("a".into()));
        let f = parse("6 / 2 / 3").unwrap();
        let Kind::Binary('/', lhs, _) = f.result.kind else {
            panic!("division expected")
        };
        assert!(matches!(lhs.kind, Kind::Binary('/', _, _)));
        assert!(matches!(
            parse("2+3").unwrap().result.kind,
            Kind::Binary('+', _, _)
        ));
    }

    #[test]
    fn rejects_dynamic_or_ambiguous_constructs_without_execution() {
        for source in [
            "import os\nprint(0)",
            "from os import system",
            "danger()",
            "x = a(2)\nx",
            "1;print(2)",
            "2//1",
            "1 > 2 > 3",
            "1e400",
            "01",
            "def f(x: int) -> int: return x",
            "def f(x: float) -> float:\nreturn x",
            "def f() -> float:\n  a=0\n   return a",
            "def f() -> float:\n  return 1\n  return 2",
            "x=1\nx=2\nprint(x)",
            "print(1)\nprint(2)",
            "x=1",
            "print((1+))",
            "2 + 3 #x\0",
        ] {
            let err = parse(source).unwrap_err();
            assert!(err.node.contains(':'), "{source}");
        }
    }

    #[test]
    fn only_exact_finite_guard_after_matching_assignment_is_supported() {
        let src = "x = 2.0\nif not -1.7976931348623157e308 <= x <= 1.7976931348623157e308: raise ArithmeticError('NON_FINITE')\nprint(x)";
        assert_eq!(parse(src).unwrap().bindings[0].1, Some(Ty::F64));
        for invalid in [
            src.replace("<= x", "<= y"),
            src.replace("ArithmeticError", "unknown"),
            src.replace("1.7976931348623157e308", "2.0"),
        ] {
            assert!(parse(&invalid).is_err());
        }
    }

    #[test]
    fn limits_both_recursive_and_linear_expression_depth() {
        for src in [
            format!("{}0{}", "(".repeat(5000), ")".repeat(5000)),
            format!("{}0", "1+".repeat(5000)),
        ] {
            assert_eq!(parse(&src).unwrap_err().code, "LIMIT");
        }
    }
}

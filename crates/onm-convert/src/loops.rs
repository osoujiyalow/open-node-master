//! Single, side-effect-free scalar accumulator loops. No source execution.
use crate::{
    Language,
    tokens::{identifier, lex},
};
use onm_core::{Diagnostic, Graph, Node, Op, Project, Subgraph, Type, Value, validate_project};
use serde_json::json;
use std::collections::BTreeMap;

const MAX: u32 = 100_000;
const SCALE: f64 = 65_536.0;

#[derive(Clone, Copy)]
enum Bound {
    For(u32),
    While(f64),
}
struct Accumulator {
    start: f64,
    step: f64,
    bound: Bound,
}

struct Input<'a> {
    tokens: &'a [String],
    lang: Language,
    line: usize,
}

impl<'a> Input<'a> {
    fn err(&self, code: &'static str) -> Diagnostic {
        Diagnostic::new(code, &format!("{}:1", self.line))
    }

    fn take(&mut self) -> Result<&'a str, Diagnostic> {
        let Some((token, rest)) = self.tokens.split_first() else {
            return Err(self.err("SYNTAX"));
        };
        self.tokens = rest;
        if token == "NEWLINE" {
            self.line += 1;
        }
        Ok(token)
    }

    fn eat(&mut self, expected: &str) -> bool {
        if self.tokens.first().is_some_and(|s| s == expected) {
            let _ = self.take();
            true
        } else {
            false
        }
    }

    fn need(&mut self, expected: &[&str]) -> Result<(), Diagnostic> {
        for token in expected {
            if !self.eat(token) {
                return Err(self.err("UNSUPPORTED"));
            }
        }
        Ok(())
    }

    fn name(&mut self) -> Result<&'a str, Diagnostic> {
        let s = self.take()?;
        if !identifier(s, self.lang)
            || matches!(s, "print" | "range" | "NEWLINE" | "INDENT" | "DEDENT")
        {
            return Err(self.err("UNSUPPORTED"));
        }
        Ok(s)
    }

    fn number(&mut self) -> Result<f64, Diagnostic> {
        let negative = self.eat("-");
        let raw = self.take()?;
        let decimal = raw.contains(['.', 'e', 'E']);
        if !raw.starts_with(|c: char| c.is_ascii_digit())
            || (!decimal && (self.lang == Language::Rust || raw.len() > 1 && raw.starts_with('0')))
        {
            return Err(self.err("SOURCE_TYPE"));
        }
        let value = raw.parse::<f64>().map_err(|_| self.err("SOURCE_TYPE"))?;
        if !value.is_finite() {
            return Err(self.err("SOURCE_TYPE"));
        }
        Ok(if negative { -value } else { value })
    }

    fn parse(&mut self) -> Result<Accumulator, Diagnostic> {
        let py = self.lang == Language::Python;
        if !py {
            self.need(&["fn", "main", "(", ")", "{", "let", "mut"])?;
        }
        let name = self.name()?;
        if self.eat(":") {
            self.need(&[if py { "float" } else { "f64" }])?;
        }
        self.need(&["="])?;
        let start = self.number()?;
        self.need(&[if py { "NEWLINE" } else { ";" }])?;
        let bound = if self.eat("for") {
            let index = if !py && self.eat("_") {
                "_"
            } else {
                self.name()?
            };
            if index == name {
                return Err(self.err("UNSUPPORTED"));
            }
            self.need(&["in"])?;
            if py {
                self.need(&["range", "("])?;
            } else {
                self.need(&["0", ".."])?;
            }
            let raw = self.take()?;
            if !raw.bytes().all(|c| c.is_ascii_digit())
                || (py && raw.len() > 1 && raw.starts_with('0'))
            {
                return Err(self.err("UNSUPPORTED"));
            }
            let count = raw.parse::<u32>().map_err(|_| self.err("LIMIT"))?;
            if py {
                self.need(&[")"])?;
            }
            Bound::For(count)
        } else {
            self.need(&["while", name, "<"])?;
            Bound::While(self.number()?)
        };
        if py {
            self.need(&[":", "NEWLINE", "INDENT"])?;
        } else {
            self.need(&["{"])?;
        }
        self.need(&[name, "+="])?;
        let step = self.number()?;
        if py {
            self.need(&["NEWLINE", "DEDENT", "print", "(", name, ")", "NEWLINE"])?;
        } else {
            self.need(&[
                ";", "}", "println", "!", "(", "\"{}\"", ",", name, ")", ";", "}",
            ])?;
        }
        if !self.tokens.is_empty() {
            return Err(self.err("UNSUPPORTED"));
        }
        Ok(Accumulator { start, step, bound })
    }
}

// Require an exact binary grid for the progression. All scaled operands and
// the final sum fit within 53 bits, so repeated f64 adds cannot stall or drift.
fn ticks(x: f64) -> Result<i128, Diagnostic> {
    let n = x * SCALE;
    if n.abs() >= (1_u64 << 53) as f64 || n.fract() != 0.0 {
        return Err(Diagnostic::new("SOURCE_TYPE", "1:1"));
    }
    Ok(n as i128)
}

fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
    Node {
        id: id.into(),
        label: String::new(),
        op,
        inputs: inputs.iter().map(|v| v.to_string()).collect(),
        after: vec![],
    }
}
fn number(id: &str, n: f64) -> Node {
    node(id, Op::Constant(Value::Number(n)), &[])
}

fn build(spec: &Accumulator) -> Result<Project, Diagnostic> {
    let start = ticks(spec.start)?;
    let step = ticks(spec.step)?;
    if step <= 0 {
        return Err(Diagnostic::new("UNSUPPORTED", "1:1"));
    }
    let count = match spec.bound {
        Bound::For(n) => i128::from(n),
        Bound::While(limit) => ((ticks(limit)? - start).max(0) + step - 1) / step,
    };
    if count > i128::from(MAX) || start + count * step >= 1_i128 << 53 {
        return Err(Diagnostic::new("LIMIT", "1:1"));
    }
    let param = |index| Op::Param {
        index,
        ty: Type::Number,
        default: None,
    };
    let mut body = Subgraph {
        id: "accumulate".into(),
        version: 1,
        output: "next".into(),
        stop: None,
        exports: vec![],
        graph: Graph {
            nodes: vec![
                node("state", param(0), &[]),
                node("index", param(1), &[]),
                number("step", spec.step),
                node("next", Op::Add, &["state", "step"]),
            ],
        },
    };
    if let Bound::While(limit) = spec.bound {
        // On this exact grid, next >= limit iff next > limit - one tick.
        body.graph.nodes.extend([
            number("limit", limit),
            number("tick", 1.0 / SCALE),
            node("before_limit", Op::Subtract, &["limit", "tick"]),
            node("done", Op::Greater, &["next", "before_limit"]),
        ]);
        body.stop = Some("done".into());
    }
    let mut nodes = vec![number("initial", spec.start)];
    if matches!(spec.bound, Bound::While(_)) && count > 0 {
        nodes.push(node(
            "loop",
            Op::WhileLoop {
                body: body.key(),
                max_iterations: MAX,
            },
            &["initial"],
        ));
    } else {
        // The engine's While is post-tested. For an initially false source
        // condition, a zero-count For preserves the seed without firing the body.
        nodes.push(number("count", count as f64));
        nodes.push(node(
            "loop",
            Op::ForLoop {
                body: body.key(),
                early_exit: false,
            },
            &["count", "initial"],
        ));
    }
    nodes.push(node("result", Op::Display, &["loop"]));
    let p = Project {
        schema_version: 2,
        graph: Graph { nodes },
        subgraphs: vec![body],
        layout: BTreeMap::from([("converter".into(), json!({"profile":"loops"}))]),
    };
    validate_project(&p)?;
    Ok(p)
}

pub fn import(src: &str, lang: Language) -> Result<Project, Diagnostic> {
    let tokens = lex(src, lang)?;
    let spec = Input {
        tokens: &tokens,
        lang,
        line: 1,
    }
    .parse()?;
    build(&spec)
}

fn constant(g: &Graph, id: &str) -> Result<f64, Diagnostic> {
    match g.nodes.iter().find(|n| n.id == id).map(|n| &n.op) {
        Some(Op::Constant(Value::Number(x))) => Ok(*x),
        _ => Err(Diagnostic::new("UNSUPPORTED", id)),
    }
}

pub fn emit(p: &Project, lang: Language) -> Result<String, Diagnostic> {
    validate_project(p)?;
    let unsupported = || Diagnostic::new("UNSUPPORTED", "loop");
    let [body] = p.subgraphs.as_slice() else {
        return Err(unsupported());
    };
    let start = constant(&p.graph, "initial")?;
    let step = constant(&body.graph, "step")?;
    let bound = if body.stop.is_some() {
        Bound::While(constant(&body.graph, "limit")?)
    } else {
        let count = constant(&p.graph, "count")?;
        if count.fract() != 0.0 || !(0.0..=f64::from(MAX)).contains(&count) {
            return Err(unsupported());
        }
        Bound::For(count as u32)
    };
    // Reconstruct from actual constants. Reject any change to control flow,
    // dependencies, ports, or secondary nodes, even if the metadata claims otherwise.
    let expected = build(&Accumulator { start, step, bound })?;
    let mut actual = p.clone();
    actual.layout.clear();
    let mut canonical = expected;
    canonical.layout.clear();
    if canonical.to_v2_bytes()? != actual.to_v2_bytes()? {
        return Err(unsupported());
    }
    let header = match bound {
        Bound::For(count) if lang == Language::Python => format!("for i in range({count})"),
        Bound::For(count) => format!("for i in 0..{count}"),
        Bound::While(limit) => format!("while total < {limit:?}"),
    };
    Ok(match lang {
        Language::Python => {
            format!("total = {start:?}\n{header}:\n    total += {step:?}\nprint(total)\n")
        }
        Language::Rust => format!(
            "fn main() {{\n    let mut total: f64 = {start:?};\n    {header} {{\n        total += {step:?};\n    }}\n    println!(\"{{}}\", total);\n}}\n"
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{Python, Rust};

    fn loop_op(p: &Project) -> &Op {
        &p.graph.nodes.iter().find(|n| n.id == "loop").unwrap().op
    }

    #[test]
    fn both_languages_survive_canonical_reordering() {
        for header in ["for i in range(5)", "while 合計 < 10.0"] {
            let source = format!("合計 = -1.5\n{header}:\n    合計 += 2.0\nprint(合計)");
            let p = import(&source, Python).unwrap();
            assert_eq!(p.layout["converter"]["profile"], "loops");
            assert_eq!(
                matches!(loop_op(&p), Op::ForLoop { .. }),
                header.starts_with("for")
            );
            let canonical = p.to_v2_bytes().unwrap();
            let reordered = Project::read(&canonical).unwrap();
            for lang in [Python, Rust] {
                let text = emit(&reordered, lang).unwrap();
                let roundtrip = import(&text, lang).unwrap();
                assert_eq!(roundtrip.to_v2_bytes().unwrap(), canonical);
            }
        }
    }

    #[test]
    fn false_pretest_does_not_trigger_post_test_body() {
        let source = "fn main(){let mut x:f64=3.0;while x<3.0{x+=1.0;}println!(\"{}\",x);}";
        let p = import(source, Rust).unwrap();
        assert!(matches!(loop_op(&p), Op::ForLoop { .. }));
        assert_eq!(constant(&p.graph, "count"), Ok(0.0));
        assert!(emit(&p, Python).unwrap().contains("while total < 3.0:"));
    }

    #[test]
    fn validates_progress_limits_and_exact_syntax() {
        for (header, step) in [
            ("for i in range(100001)", "1"),
            ("for i in range(100000)", "10000000000.0"),
            ("while x < 100001.0", "1.0"),
            ("while x < 5", "0"),
            ("while x < 5", "-1"),
            ("while x < 5", "0.1"),
            ("while x < 5", "fn()"),
            ("for x in range(3)", "1"),
            ("for i in range(3)", "i"),
            ("for i in range(3)", "1\n    print(x)"),
        ] {
            let text = format!("x = 0.0\n{header}:\n    x += {step}\nprint(x)");
            assert!(import(&text, Python).is_err(), "{text}");
        }
        let text = "x = 0.0\nwhile x < 100000.0:\n    x += 1.0\nprint(x)";
        assert!(import(text, Python).is_ok());
    }

    #[test]
    fn reads_actual_literals_and_refuses_unrepresentable_edits() {
        let mut p = import("x=0.0\nfor i in range(4):\n    x += 1.0\nprint(x)", Python).unwrap();
        let nodes = &mut p.subgraphs[0].graph.nodes;
        nodes.iter_mut().find(|n| n.id == "step").unwrap().op = Op::Constant(Value::Number(2.5));
        assert!(emit(&p, Rust).unwrap().contains("total += 2.5;"));
        p.subgraphs[0]
            .graph
            .nodes
            .iter_mut()
            .find(|n| n.id == "next")
            .unwrap()
            .op = Op::Subtract;
        validate_project(&p).unwrap();
        assert_eq!(emit(&p, Python).unwrap_err().code, "UNSUPPORTED");
    }
}

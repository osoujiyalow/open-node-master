//! A closed, zero-argument expression subset. Only literal operands can enter
//! the graph. Export reads those operands back, never a cached source string.
use crate::{
    Language::{self, Python, Rust},
    tokens::{identifier, lex, quote, string},
};
use onm_core::{Diagnostic, Graph, Node, Op, Project, Value, validate_project};
use serde_json::json;

fn unsupported() -> Diagnostic {
    Diagnostic::new("UNSUPPORTED", "data")
}

fn wrong_type() -> Diagnostic {
    Diagnostic::new("SOURCE_TYPE", "data")
}

struct Data {
    value: Value,
    op: Option<Op>,
    right: Option<String>,
}

// Python's compensated sum and ONM's ordered sum can differ. Require that
// each addition be exactly representable, using the TwoSum residual.
fn exact_sum(items: &[f64]) -> Result<(), Diagnostic> {
    let mut total = 0.0;
    for &x in items {
        let next = total + x;
        let part = next - total;
        if !next.is_finite() || (total - (next - part)) + (x - part) != 0.0 {
            return Err(unsupported());
        }
        total = next;
    }
    Ok(())
}

fn array(tokens: &[&str], lang: Language, op: Option<Op>) -> Result<Data, Diagnostic> {
    let mut items = Vec::new();
    let mut tail = tokens;
    while !tail.is_empty() {
        let negative = tail[0] == "-";
        let (&literal, rest) = tail[usize::from(negative)..]
            .split_first()
            .ok_or_else(unsupported)?;
        if !literal.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(unsupported());
        }
        let floating = literal.contains(['.', 'e', 'E']);
        if lang == Rust && !floating {
            return Err(wrong_type());
        }
        if !floating {
            if literal.len() > 1 && literal.starts_with('0') {
                return Err(unsupported());
            }
            if literal.parse::<u64>().map_or(true, |x| x > 1 << 53) {
                return Err(Diagnostic::new("INTEGER_RANGE", "array"));
            }
        }
        let n = literal.parse::<f64>().map_err(|_| unsupported())?;
        if !n.is_finite() {
            return Err(wrong_type());
        }
        items.push(if negative && (floating || n != 0.0) {
            -n
        } else {
            n
        });
        tail = match rest {
            [] => break,
            [",", rest @ ..] => rest,
            _ => return Err(unsupported()),
        };
    }
    // A bare empty Rust array has no inferred element type in a method call.
    if items.is_empty() && op.is_some() && (lang == Rust || op == Some(Op::Sum)) {
        return Err(unsupported());
    }
    if op == Some(Op::Sum) {
        exact_sum(&items)?;
    }
    Ok(Data {
        value: Value::Array(items),
        op,
        right: None,
    })
}

fn parse(expr: &[&str], lang: Language) -> Result<Data, Diagnostic> {
    let text = |token: &str, op, right| {
        Ok(Data {
            value: Value::Text(string(token, lang)?),
            op,
            right,
        })
    };
    match (lang, expr) {
        (_, ["[", xs @ .., "]"]) => array(xs, lang, None),
        (Python, ["sum", "(", "[", xs @ .., "]", ")"]) => array(xs, lang, Some(Op::Sum)),
        (Rust, ["[", rest @ ..])
            if rest.ends_with(&["sum", "(", ")"])
                || rest.ends_with(&["sum", "::", "<", "f64", ">", "(", ")"]) =>
        {
            let xs = rest.strip_suffix(&["(", ")"]).ok_or_else(unsupported)?;
            let xs = xs.strip_suffix(&["::", "<", "f64", ">"]).unwrap_or(xs);
            let xs = xs
                .strip_suffix(&["]", ".", "iter", "(", ")", ".", "sum"])
                .ok_or_else(unsupported)?;
            array(xs, lang, Some(Op::Sum))
        }
        (Python, ["len", "(", "[", xs @ .., "]", ")"])
        | (Rust, ["[", xs @ .., "]", ".", "len", "(", ")"]) => array(xs, lang, Some(Op::Size)),
        (Python, [s]) | (Rust, ["String", "::", "from", "(", s, ")"]) => text(s, None, None),
        (Python, [s, "+", r]) | (Rust, ["String", "::", "from", "(", s, ")", "+", r]) => {
            text(s, Some(Op::Concat), Some(string(r, lang)?))
        }
        (Python, ["len", "(", s, ")"])
        | (Rust, [s, ".", "chars", "(", ")", ".", "count", "(", ")"]) => {
            text(s, Some(Op::Length), None)
        }
        (Python, ["len", "(", s, ".", "encode", "(", ")", ")"])
        | (Rust, [s, ".", "len", "(", ")"]) => text(s, Some(Op::ByteLength), None),
        (Python, ["len", "(", s, ".", "encode", "(", codec, ")", ")"])
            if string(codec, lang)?.eq_ignore_ascii_case("utf-8") =>
        {
            text(s, Some(Op::ByteLength), None)
        }
        _ => Err(unsupported()),
    }
}

impl Data {
    fn ty(&self, lang: Language) -> String {
        match (&self.value, &self.op, lang) {
            (_, Some(Op::Size | Op::Length | Op::ByteLength), Python) => "int",
            (_, Some(Op::Size | Op::Length | Op::ByteLength), Rust) => "usize",
            (_, Some(Op::Sum), Python) => "float",
            (_, Some(Op::Sum), Rust) => "f64",
            (Value::Array(_), None, Python) => "list[float]",
            (Value::Array(xs), None, Rust) => return format!("[f64;{}]", xs.len()),
            (_, _, Python) => "str",
            (_, _, Rust) => "String",
        }
        .into()
    }

    fn graph(self) -> Graph {
        let mut nodes = vec![];
        let mut push = |id: &str, op, inputs: Vec<&str>| {
            nodes.push(Node {
                id: id.into(),
                op,
                label: String::new(),
                after: vec![],
                inputs: inputs.into_iter().map(String::from).collect(),
            })
        };
        push("data", Op::Constant(self.value), vec![]);
        if let Some(right) = self.right {
            push("right", Op::Constant(Value::Text(right)), vec![]);
            push("operation", Op::Concat, vec!["data", "right"]);
            push("result", Op::Display, vec!["operation"]);
        } else if let Some(op) = self.op {
            push("operation", op, vec!["data"]);
            push("result", Op::Display, vec!["operation"]);
        } else {
            push("result", Op::Display, vec!["data"]);
        }
        Graph { nodes }
    }
}

pub fn import(src: &str, lang: Language) -> Result<Project, Diagnostic> {
    let tokens = lex(src, lang)?;
    let words: Vec<_> = tokens.iter().map(String::as_str).collect();
    let (name, ret, expr) = match (lang, words.as_slice()) {
        (Python, ["def", name, "(", ")", parts @ .., "NEWLINE", "DEDENT"]) => {
            let i = parts
                .iter()
                .position(|s| *s == ":")
                .ok_or_else(unsupported)?;
            let expr = parts[i..]
                .strip_prefix(&[":", "NEWLINE", "INDENT", "return"])
                .ok_or_else(unsupported)?;
            (*name, &parts[..i], expr)
        }
        (Rust, ["fn", name, "(", ")", parts @ .., "}"]) => {
            let i = parts
                .iter()
                .position(|s| *s == "{")
                .ok_or_else(unsupported)?;
            let expr = match &parts[i + 1..] {
                ["return", e @ .., ";"] => e,
                e => e,
            };
            (*name, &parts[..i], expr)
        }
        _ => return Err(unsupported()),
    };
    if !identifier(name, lang) {
        return Err(unsupported());
    }
    let data = parse(expr, lang)?;
    let correct = match ret {
        [] => lang == Python,
        ["->", ty] => *ty == data.ty(lang),
        ["->", "list", "[", "float", "]"] => lang == Python && data.ty(lang) == "list[float]",
        ["->", "[", "f64", ";", n, "]"] => {
            lang == Rust
                && matches!(&data.value,Value::Array(xs) if data.op.is_none() && *n==xs.len().to_string())
        }
        _ => false,
    };
    if !correct {
        return Err(wrong_type());
    }
    let p = Project {
        schema_version: 2,
        graph: data.graph(),
        subgraphs: vec![],
        layout: [("converter".into(), json!({"profile":"data"}))].into(),
    };
    validate_project(&p)?;
    Ok(p)
}

// Recognize complete expression graphs, following actual wires. Reject any
// disconnected work, extra outputs, ordering constraints, or subgraphs.
fn read(p: &Project) -> Result<Data, Diagnostic> {
    validate_project(p)?;
    let nodes = &p.graph.nodes;
    if !p.subgraphs.is_empty() || nodes.iter().any(|n| !n.after.is_empty()) {
        return Err(unsupported());
    }
    let input = |node: &Node, index: usize| {
        nodes
            .iter()
            .find(|n| Some(&n.id) == node.inputs.get(index))
            .ok_or_else(unsupported)
    };
    let display = nodes
        .iter()
        .find(|n| n.op == Op::Display)
        .ok_or_else(unsupported)?;
    let out = input(display, 0)?;
    let (data, op, right) = match &out.op {
        Op::Constant(_) => (out, None, None),
        Op::Length | Op::ByteLength | Op::Sum | Op::Size => {
            (input(out, 0)?, Some(out.op.clone()), None)
        }
        Op::Concat => {
            let rhs = input(out, 1)?;
            let Op::Constant(Value::Text(s)) = &rhs.op else {
                return Err(unsupported());
            };
            if out.inputs[0] == out.inputs[1] {
                return Err(unsupported());
            }
            (input(out, 0)?, Some(Op::Concat), Some(s.clone()))
        }
        _ => return Err(unsupported()),
    };
    if nodes.len() != 2 + usize::from(op.is_some()) + usize::from(right.is_some()) {
        return Err(unsupported());
    }
    let Op::Constant(value @ (Value::Text(_) | Value::Array(_))) = &data.op else {
        return Err(unsupported());
    };
    Ok(Data {
        value: value.clone(),
        op,
        right,
    })
}

pub fn emit(p: &Project, lang: Language) -> Result<String, Diagnostic> {
    let data = read(p)?;
    let ty = data.ty(lang);
    let literal = match &data.value {
        Value::Text(s) => quote(s, lang)?,
        Value::Array(items) => {
            if items.len() > 65536 / 4 {
                return Err(Diagnostic::new("LIMIT", "array"));
            }
            if data.op == Some(Op::Sum) {
                exact_sum(items)?;
            }
            if items.is_empty() && data.op.is_some() && (lang == Rust || data.op == Some(Op::Sum)) {
                return Err(unsupported());
            }
            let values = items.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>();
            format!("[{}]", values.join(", "))
        }
        _ => return Err(unsupported()),
    };
    let expr = match (lang, &data.op) {
        (Python, None) => literal,
        (Rust, None) if matches!(&data.value, Value::Array(_)) => literal,
        (Rust, None) => format!("String::from({literal})"),
        (Python, Some(Op::Length | Op::Size)) => format!("len({literal})"),
        (Rust, Some(Op::Size | Op::ByteLength)) => format!("{literal}.len()"),
        (Python, Some(Op::ByteLength)) => format!("len({literal}.encode(\"utf-8\"))"),
        (Rust, Some(Op::Length)) => format!("{literal}.chars().count()"),
        (Python, Some(Op::Sum)) => format!("sum({literal})"),
        (Rust, Some(Op::Sum)) => format!("{literal}.iter().sum::<f64>()"),
        (_, Some(Op::Concat)) => {
            let rhs = quote(data.right.as_deref().ok_or_else(unsupported)?, lang)?;
            if lang == Rust {
                format!("String::from({literal}) + {rhs}")
            } else {
                format!("{literal} + {rhs}")
            }
        }
        _ => return Err(unsupported()),
    };
    let code = match lang {
        Python => format!("def calculate() -> {ty}:\n    return {expr}\n"),
        Rust => format!("fn calculate() -> {ty} {{ {expr} }}\n"),
    };
    if code.len() > 65536 {
        return Err(Diagnostic::new("LIMIT", "data"));
    }
    lex(&code, lang)?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_graphs_round_trip_without_running_source() {
        for (ty, expr) in [
            ("float", "sum([1.0, -2.5, 3.0])"),
            ("int", "len([1.0, 2.0, 3.0])"),
            ("list[float]", "[1.0, 2.0e-5, -0.0]"),
            ("list[float]", "[]"),
            ("int", r#"len("測定😀")"#),
            ("int", r#"len("測定😀".encode("utf-8"))"#),
            ("str", r#""測" + '定'"#),
            ("str", r#""a\n\"b\\😀""#),
        ] {
            let src = format!("def 測定() -> {ty}:\n    return {expr}\n");
            let p = import(&src, Python).unwrap();
            assert_eq!(p.layout["converter"]["profile"], "data");
            for lang in [Rust, Python] {
                let code = emit(&p, lang).unwrap();
                assert_eq!(import(&code, lang).unwrap().graph, p.graph, "{code}");
            }
        }
    }

    #[test]
    fn approved_rust_forms_and_unicode_counts() {
        let sum = import(
            "fn measure() -> f64 { [1.0, 2.5, 3.0].iter().sum::<f64>() }",
            Rust,
        )
        .unwrap();
        assert_eq!(sum.graph.nodes[1].op, Op::Sum);
        let s = import(r#"fn size() -> usize { "測定😀".len() }"#, Rust).unwrap();
        assert_eq!(s.graph.nodes[1].op, Op::ByteLength);
        assert!(emit(&s, Python).unwrap().contains("encode"));
        let c = import(r#"fn chars() -> usize { "測定😀".chars().count() }"#, Rust).unwrap();
        assert_eq!(c.graph.nodes[1].op, Op::Length);
        assert!(!emit(&c, Python).unwrap().contains("encode"));
    }

    #[test]
    fn edits_follow_wires_and_extra_work_is_rejected() {
        let mut p = import(r#"fn join() -> String { String::from("a") + "b" }"#, Rust).unwrap();
        p.graph.nodes[0].op = Op::Constant(Value::Text("新".into()));
        p.graph.nodes[2].inputs.reverse();
        p.graph.nodes.reverse();
        assert!(emit(&p, Python).unwrap().contains(r#""b" + "新""#));
        let mut extra = p.graph.nodes.last().unwrap().clone();
        extra.id = "extra".into();
        p.graph.nodes.push(extra);
        assert!(emit(&p, Python).is_err());
        p.graph.nodes.pop();
        p.graph.nodes[0].after.push("right".into());
        assert!(emit(&p, Rust).is_err());
    }

    #[test]
    fn reject_ambiguous_or_lossy_forms() {
        for e in [
            "sum([1.0e16,1.0,-1.0e16])",
            "sum([1e309])",
            "[9007199254740993]",
            "[1,,2]",
            "[-]",
            "[True]",
            "[1, other()]",
            "[1] + [2]",
            r#"len("測".encode("ascii"))"#,
        ] {
            assert!(
                import(&format!("def f():\n    return {e}"), Python).is_err(),
                "{e}"
            );
        }
        for code in [
            "fn f() -> [f64; 1] { [1.0, 2.0] }",
            "fn f() -> [f64; 1] { [1] }",
            r#"fn f() -> usize { "x".len() } fn g() {}"#,
        ] {
            assert!(import(code, Rust).is_err(), "{code}");
        }
    }
}

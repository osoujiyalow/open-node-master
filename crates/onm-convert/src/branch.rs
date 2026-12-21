//! A branch is one text selector and a mandatory, typed fallback. No expressions
//! or user-provided source fragments are evaluated, even in unreachable arms.
use crate::{Language, tokens};
use onm_core::{Diagnostic, Graph, Node, Op, Project, Subgraph, Type, Value, validate_project};
use serde_json::json;
use std::{collections::BTreeMap, fmt::Write};

type Parsed<T> = Result<T, Diagnostic>;
type Arms = BTreeMap<String, Value>;

struct Parser<'a> {
    lang: Language,
    rest: &'a [String],
    line: usize,
}

impl<'a> Parser<'a> {
    fn error(&self, code: &'static str) -> Diagnostic {
        Diagnostic::new(code, &format!("{}:1", self.line))
    }

    fn take(&mut self) -> Parsed<&'a str> {
        let (token, rest) = self
            .rest
            .split_first()
            .ok_or_else(|| self.error("SYNTAX"))?;
        self.rest = rest;
        if token == "NEWLINE" {
            self.line += 1;
        }
        Ok(token)
    }

    fn eat(&mut self, token: &str) -> bool {
        self.rest.first().is_some_and(|x| x == token) && self.take().is_ok()
    }

    fn expect(&mut self, token: &str) -> Parsed<()> {
        self.eat(token)
            .then_some(())
            .ok_or_else(|| self.error("UNSUPPORTED"))
    }

    fn identifier(&mut self) -> Parsed<&'a str> {
        let raw = self.take()?;
        if !tokens::identifier(raw, self.lang) {
            return Err(self.error("SYNTAX"));
        }
        Ok(raw)
    }

    fn string(&mut self) -> Parsed<String> {
        let raw = self.take()?;
        tokens::string(raw, self.lang).map_err(|_| self.error("SOURCE_TYPE"))
    }

    fn literal(&mut self, ty: Type) -> Parsed<Value> {
        let py = self.lang == Language::Python;
        match ty {
            Type::Text => Ok(Value::Text(self.string()?)),
            Type::Bool if self.eat(if py { "True" } else { "true" }) => Ok(Value::Bool(true)),
            Type::Bool if self.eat(if py { "False" } else { "false" }) => Ok(Value::Bool(false)),
            Type::Number => {
                let negative = self.eat("-");
                let raw = self.take()?;
                if !raw.starts_with(|c: char| c.is_ascii_digit()) {
                    return Err(self.error("SOURCE_TYPE"));
                }
                if !raw.contains(['.', 'e', 'E']) {
                    // Python integer literals can only travel through numeric wires
                    // when represented exactly. Rust f64 needs a float literal.
                    if !py || (raw.starts_with('0') && raw.len() > 1) {
                        return Err(self.error("SOURCE_TYPE"));
                    }
                    let n = raw
                        .parse::<u64>()
                        .ok()
                        .filter(|&n| n <= 1 << 53)
                        .ok_or_else(|| self.error("INTEGER_RANGE"))?;
                    if n == 0 {
                        return Ok(Value::Number(0.0));
                    }
                }
                let value = raw
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| self.error("SOURCE_TYPE"))?;
                Ok(Value::Number(if negative { -value } else { value }))
            }
            _ => Err(self.error("SOURCE_TYPE")),
        }
    }

    fn block(&mut self, ty: Type) -> Parsed<Value> {
        if self.lang == Language::Rust {
            self.expect("{")?;
            let value = self.literal(ty)?;
            self.expect("}")?;
            return Ok(value);
        }
        for s in [":", "NEWLINE", "INDENT", "return"] {
            self.expect(s)?;
        }
        let value = self.literal(ty)?;
        self.expect("NEWLINE")?;
        self.expect("DEDENT")?;
        Ok(value)
    }

    fn branches(&mut self, key: &str, ty: Type) -> Parsed<Op> {
        let mut arms = Arms::new();
        let is_match = self.lang == Language::Rust && self.eat("match");
        if is_match {
            self.expect(key)?;
            self.expect("{")?;
        } else {
            self.expect("if")?;
        }
        let default = loop {
            if is_match && self.eat("_") {
                self.expect("=>")?;
                let value = self.literal(ty)?;
                self.eat(",");
                self.expect("}")?;
                break value;
            }
            if !is_match {
                self.expect(key)?;
                self.expect("==")?;
            }
            let literal = self.string()?;
            let value = if is_match {
                self.expect("=>")?;
                let value = self.literal(ty)?;
                self.expect(",")?;
                value
            } else {
                self.block(ty)?
            };
            // Even equivalent duplicate keys would erase source order.
            if arms.insert(literal, value).is_some() {
                return Err(self.error("UNSUPPORTED"));
            }
            if is_match || (self.lang == Language::Python && self.eat("elif")) {
                continue;
            }
            self.expect("else")?;
            if self.lang == Language::Rust && self.eat("if") {
                continue;
            }
            break self.block(ty)?;
        };
        if arms.is_empty() {
            return Err(self.error("UNSUPPORTED"));
        }
        Ok(Op::Case { arms, default })
    }
}

pub fn import(src: &str, lang: Language) -> Parsed<Project> {
    let tokens = tokens::lex(src, lang)?;
    let mut p = Parser {
        lang,
        rest: &tokens,
        line: 1,
    };
    let py = lang == Language::Python;
    p.expect(if py { "def" } else { "fn" })?;
    let name = p.identifier()?;
    p.expect("(")?;
    let key = p.identifier()?;
    p.expect(":")?;
    if !py {
        p.expect("&")?;
    }
    p.expect("str")?;
    p.expect(")")?;
    p.expect("->")?;
    let ty = match (lang, p.take()?) {
        (Language::Python, "float") | (Language::Rust, "f64") => Type::Number,
        (_, "bool") => Type::Bool,
        (Language::Python, "str") => Type::Text,
        (Language::Rust, "&") => {
            p.expect("str")?;
            Type::Text
        }
        _ => return Err(p.error("SOURCE_TYPE")),
    };
    if py {
        for s in [":", "NEWLINE", "INDENT"] {
            p.expect(s)?;
        }
    } else {
        p.expect("{")?;
    }
    let branch = p.branches(key, ty)?;
    p.expect(if py { "DEDENT" } else { "}" })?;
    if !p.rest.is_empty() {
        return Err(p.error("UNSUPPORTED"));
    }
    let node = |id: &str, label: &str, op: Op, inputs: &[&str]| Node {
        id: id.to_owned(),
        label: label.to_owned(),
        op,
        inputs: inputs.iter().map(|s| s.to_string()).collect(),
        after: vec![],
    };
    let function = Subgraph {
        id: "function".into(),
        version: 1,
        output: "branch".into(),
        exports: vec![],
        stop: None,
        graph: Graph {
            nodes: vec![
                node(
                    "p0",
                    key,
                    Op::Param {
                        index: 0,
                        ty: Type::Text,
                        default: None,
                    },
                    &[],
                ),
                node("branch", "", branch, &["p0"]),
            ],
        },
    };
    let main = Graph {
        nodes: vec![
            node("arg0", key, Op::Constant(Value::Text(String::new())), &[]),
            node("call", name, Op::Call(function.key()), &["arg0"]),
            node("result", "結果 / Result", Op::Display, &["call"]),
        ],
    };
    let metadata = json!({"name":name,"language":format!("{lang:?}"),"profile":"branch"});
    let project = Project {
        schema_version: 2,
        graph: main,
        subgraphs: vec![function],
        layout: BTreeMap::from([("converter".into(), metadata)]),
    };
    validate_project(&project)?;
    Ok(project)
}

fn unsupported(id: &str) -> Diagnostic {
    Diagnostic::new("UNSUPPORTED", id)
}

fn required<'a>(graph: &'a Graph, id: &str, inputs: &[&str]) -> Parsed<&'a Op> {
    graph
        .nodes
        .iter()
        .find(|n| n.id == id && n.inputs == inputs && n.after.is_empty())
        .map(|n| &n.op)
        .ok_or_else(|| unsupported(id))
}

fn cases(p: &Project) -> Parsed<(&Arms, &Value)> {
    validate_project(p)?;
    let [f] = p.subgraphs.as_slice() else {
        return Err(unsupported("subgraphs"));
    };
    if f.id != "function"
        || f.version != 1
        || f.output != "branch"
        || f.stop.is_some()
        || !f.exports.is_empty()
        || f.graph.nodes.len() != 2
        || p.graph.nodes.len() != 3
        || !matches!(
            required(&p.graph, "arg0", &[])?,
            Op::Constant(Value::Text(_))
        )
        || required(&p.graph, "call", &["arg0"])? != &Op::Call(f.key())
        || required(&p.graph, "result", &["call"])? != &Op::Display
        || !matches!(
            required(&f.graph, "p0", &[])?,
            Op::Param {
                index: 0,
                ty: Type::Text,
                default: None
            }
        )
    {
        return Err(unsupported("function"));
    }
    match required(&f.graph, "branch", &["p0"])? {
        Op::Case { arms, default } if !arms.is_empty() => Ok((arms, default)),
        _ => Err(unsupported("branch")),
    }
}

fn literal(value: &Value, lang: Language) -> Parsed<String> {
    match value {
        Value::Text(s) => tokens::quote(s, lang),
        Value::Number(x) => Ok(format!("{x:?}")),
        Value::Bool(b) if lang == Language::Python => {
            Ok(if *b { "True" } else { "False" }.to_owned())
        }
        Value::Bool(b) => Ok(b.to_string()),
        Value::Enum(_)
        | Value::IndexOption { .. }
        | Value::RngState { .. }
        | Value::Complex { .. }
        | Value::Fixed { .. }
        | Value::BitSet { .. }
        | Value::Path { .. }
        | Value::Timestamp { .. }
        | Value::Bytes { .. }
        | Value::Set { .. }
        | Value::BoolSet { .. }
        | Value::BoolTensor { .. }
        | Value::Array(_)
        | Value::Typed(_)
        | Value::Vector(_)
        | Value::Tensor(_) => Err(unsupported("branch")),
    }
}

pub fn emit(p: &Project, lang: Language) -> Parsed<String> {
    let (arms, default) = cases(p)?;
    let ty = match (lang, default.ty()) {
        (Language::Python, Type::Number) => "float",
        (Language::Rust, Type::Number) => "f64",
        (_, Type::Bool) => "bool",
        (Language::Python, Type::Text) => "str",
        (Language::Rust, Type::Text) => "&str",
        (
            _,
            Type::Enum
            | Type::IndexOption
            | Type::RngState
            | Type::Complex(_)
            | Type::Fixed { .. }
            | Type::BitSet { .. }
            | Type::Path
            | Type::Timestamp
            | Type::Bytes
            | Type::Set(_)
            | Type::BoolSet
            | Type::BoolTensor { .. }
            | Type::Array
            | Type::Scalar(_)
            | Type::Vector(_)
            | Type::Tensor { .. },
        ) => {
            return Err(unsupported("branch"));
        }
    };
    let mut src = match lang {
        Language::Python => format!("def calculate(arg0: str) -> {ty}:\n"),
        Language::Rust => format!("fn calculate(arg0: &str) -> {ty} {{\n    match arg0 {{\n"),
    };
    for (i, (key, val)) in arms.iter().enumerate() {
        let key = tokens::quote(key, lang)?;
        let val = literal(val, lang)?;
        match lang {
            Language::Python => {
                let clause = if i == 0 { "if" } else { "elif" };
                writeln!(src, "    {clause} arg0 == {key}:\n        return {val}").unwrap();
            }
            Language::Rust => writeln!(src, "        {key} => {val},").unwrap(),
        }
    }
    let default = literal(default, lang)?;
    match lang {
        Language::Python => writeln!(src, "    else:\n        return {default}").unwrap(),
        Language::Rust => writeln!(src, "        _ => {default},\n    }}\n}}").unwrap(),
    }
    Ok(src)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{Python, Rust};

    const PY: &str = "def calculate(key: str) -> float:\n    if key == \"開始\":\n        return 1.0\n    elif key == \"停止\":\n        return -2.0\n    else:\n        return 0.0\n";
    const RS: &str = r#"fn calculate(key: &str) -> f64 {
        match key { "開始" => 1.0, "停止" => -2.0, _ => 0.0, }
    }"#;

    #[test]
    fn equality_chains_and_matches_share_one_case_graph() {
        let p = import(PY, Python).unwrap();
        let q = import(RS, Rust).unwrap();
        assert_eq!(p.subgraphs, q.subgraphs);
        assert_eq!(p.layout["converter"]["profile"], "branch");
        let (arms, default) = cases(&p).unwrap();
        assert_eq!(arms["開始"], Value::Number(1.0));
        assert_eq!(arms["停止"], Value::Number(-2.0));
        assert_eq!(default, &Value::Number(0.0));
        for lang in [Rust, Python] {
            let src = emit(&p, lang).unwrap();
            let again = import(&src, lang).unwrap();
            assert_eq!(cases(&again).unwrap(), (arms, default));
        }
    }

    #[test]
    fn rust_conditional_syntax_and_boolean_literals() {
        let p = import(
            r#"fn enabled(s: &str) -> bool {
            if s == "" { true } else if s == "?" { false } else { true }
        }"#,
            Rust,
        )
        .unwrap();
        let src = emit(&p, Python).unwrap();
        assert!(src.contains("return True"));
        assert!(src.contains("return False"));
        assert_eq!(
            cases(&import(&src, Python).unwrap()).unwrap(),
            cases(&p).unwrap()
        );
    }

    #[test]
    fn quote_live_graph_text_without_evaluating_it() {
        let mut p = import(
            r#"fn label(key: &str) -> &str {
            match key { "開始" => "start", _ => "idle" }
        }"#,
            Rust,
        )
        .unwrap();
        p.layout.get_mut("converter").unwrap()["name"] = json!("untrusted()");
        let Op::Case { arms, .. } = &mut p.subgraphs[0].graph.nodes[1].op else {
            panic!()
        };
        let key = "a\"\nreturn bad() #\\";
        arms.insert(key.into(), Value::Text("a\"; }\n//x".into()));
        p.graph.nodes.reverse();
        p.subgraphs[0].graph.nodes.reverse();
        for lang in [Rust, Python] {
            let src = emit(&p, lang).unwrap();
            assert!(!src.contains("untrusted()"));
            assert!(!src.contains("\nreturn bad()"));
            assert_eq!(
                cases(&import(&src, lang).unwrap()).unwrap(),
                cases(&p).unwrap()
            );
        }
    }

    #[test]
    fn malformed_conditions_and_side_effects_fail_closed() {
        for bad in [
            PY.replace("停止", "開始"),
            PY.replace("elif key", "elif other"),
            PY.replace("return 1.0", "return run()"),
            PY.replace("return 1.0", "return 1e999"),
            PY.replace("return 1.0", "return True"),
            PY.replace("return 1.0", "return 9007199254740993"),
            PY.replace("    else:\n        return 0.0", ""),
            PY.to_owned() + "print(1)\n",
        ] {
            assert!(import(&bad, Python).is_err(), "{bad}");
        }
        for bad in [
            RS.replace("_ => 0.0,", ""),
            RS.replace("1.0", "1"),
            RS.replace("1.0", "run()"),
            RS.replace("開始", "停止"),
            RS.replace("match key", "match other"),
        ] {
            assert!(import(&bad, Rust).is_err(), "{bad}");
        }
    }

    #[test]
    fn reject_extra_or_modified_nodes_instead_of_dropping_them() {
        let mut p = import(PY, Python).unwrap();
        let mut extra = p.graph.nodes[0].clone();
        extra.id = "extra".into();
        p.graph.nodes.push(extra);
        assert_eq!(emit(&p, Python).unwrap_err().code, "UNSUPPORTED");
        p.graph.nodes.pop();
        p.subgraphs[0].graph.nodes[1].inputs.clear();
        assert_eq!(emit(&p, Rust).unwrap_err().code, "ARITY");
    }
}

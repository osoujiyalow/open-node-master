//! Pure f64 function libraries. Calls are explicit nodes. Additional tuple
//! members are named public producers reached through Port nodes.
use crate::{Language, tokens};
use onm_core::{Diagnostic, Graph, Node, Op, Project, Subgraph, Type, Value, validate_project};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

type R<T> = Result<T, Diagnostic>;
fn reject(id: &str) -> Diagnostic {
    Diagnostic::new("UNSUPPORTED", id)
}
fn scalar(lang: Language) -> &'static str {
    if lang == Language::Rust {
        "f64"
    } else {
        "float"
    }
}
fn node(id: &str, op: Op, inputs: Vec<String>) -> Node {
    Node {
        id: id.into(),
        op,
        inputs,
        label: String::new(),
        after: vec![],
    }
}

struct Body<'a> {
    input: &'a [String],
    lang: Language,
    defs: &'a BTreeMap<String, Subgraph>,
    values: BTreeMap<String, String>,
    nodes: Vec<Node>,
    line: usize,
}
impl Body<'_> {
    fn error(&self) -> Diagnostic {
        reject(&format!("{}:1", self.line))
    }
    fn peek(&self) -> &str {
        self.input.first().map_or("", String::as_str)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() != s {
            return false;
        }
        self.input = &self.input[1..];
        if s == "NEWLINE" {
            self.line += 1;
        }
        true
    }
    fn need(&mut self, s: &str) -> R<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.error())
        }
    }
    fn name(&mut self) -> R<String> {
        if !tokens::identifier(self.peek(), self.lang) {
            return Err(self.error());
        }
        let name = self.peek().to_owned();
        self.input = &self.input[1..];
        Ok(name)
    }
    fn add(&mut self, op: Op, inputs: Vec<String>) -> R<String> {
        if self.nodes.len() >= 1024 {
            return Err(Diagnostic::new("LIMIT", "1:1"));
        }
        let id = format!("n{}", self.nodes.len());
        self.nodes.push(node(&id, op, inputs));
        Ok(id)
    }
    fn bind(&mut self, name: String, id: String) -> R<()> {
        if self.values.insert(name, id).is_some() {
            return Err(self.error());
        }
        Ok(())
    }
    fn expr(&mut self, depth: usize, minimum: u8) -> R<Vec<String>> {
        if depth > 48 {
            return Err(Diagnostic::new("LIMIT", "1:1"));
        }
        let mut lhs = if self.eat("(") {
            let values = self.series(depth + 1)?;
            self.need(")")?;
            values
        } else if tokens::identifier(self.peek(), self.lang) {
            let name = self.name()?;
            if self.eat("(") {
                if self.values.contains_key(&name) {
                    return Err(self.error());
                }
                let mut args = vec![];
                while !self.eat(")") {
                    let mut arg = self.expr(depth + 1, 0)?;
                    if arg.len() != 1 {
                        return Err(self.error());
                    }
                    args.append(&mut arg);
                    if !self.eat(",") {
                        self.need(")")?;
                        break;
                    }
                }
                let def = self.defs.get(&name).ok_or_else(|| self.error())?;
                let call = self.add(Op::Call(def.key()), args)?;
                let mut result = vec![call.clone()];
                for id in &def.exports {
                    result.push(self.add(Op::Port { id: id.clone() }, vec![call.clone()])?);
                }
                result
            } else {
                vec![self.values.get(&name).ok_or_else(|| self.error())?.clone()]
            }
        } else {
            let neg = self.eat("-");
            let s = self.peek();
            if !s.starts_with(|c: char| c.is_ascii_digit() || c == '.')
                || !s.contains(['.', 'e', 'E'])
            {
                return Err(self.error());
            }
            let x = s.parse::<f64>().map_err(|_| self.error())?;
            if !x.is_finite() {
                return Err(self.error());
            }
            self.input = &self.input[1..];
            vec![self.add(
                Op::Constant(Value::Number(if neg { -x } else { x })),
                vec![],
            )?]
        };
        loop {
            let (op, rank) = match self.peek() {
                "+" => (Op::Add, 1),
                "-" => (Op::Subtract, 1),
                "*" => (Op::Multiply, 2),
                "/" => (Op::Divide, 2),
                _ => break,
            };
            if rank < minimum {
                break;
            }
            self.input = &self.input[1..];
            let mut rhs = self.expr(depth + 1, rank + 1)?;
            if lhs.len() != 1 || rhs.len() != 1 {
                return Err(self.error());
            }
            lhs.append(&mut rhs);
            lhs = vec![self.add(op, lhs)?];
        }
        Ok(lhs)
    }
    fn series(&mut self, depth: usize) -> R<Vec<String>> {
        let mut values = self.expr(depth, 0)?;
        if self.peek() == "," && values.len() != 1 {
            return Err(self.error());
        }
        while self.eat(",") {
            let mut item = self.expr(depth, 0)?;
            if item.len() != 1 {
                return Err(self.error());
            }
            values.append(&mut item);
        }
        Ok(values)
    }
    fn definition(mut self) -> R<Subgraph> {
        let rust = self.lang == Language::Rust;
        let ty = scalar(self.lang);
        let id = self.name()?;
        self.need("(")?;
        while !self.eat(")") {
            let name = self.name()?;
            self.need(":")?;
            self.need(ty)?;
            let index = self.values.len();
            if index >= 64 {
                return Err(Diagnostic::new("LIMIT", "1:1"));
            }
            let n = self.add(
                Op::Param {
                    index,
                    ty: Type::Number,
                    default: None,
                },
                vec![],
            )?;
            self.nodes.last_mut().unwrap().label = name.clone();
            self.bind(name, n)?;
            if !self.eat(",") {
                self.need(")")?;
                break;
            }
        }
        self.need("->")?;
        let tuple = if rust {
            self.eat("(")
        } else {
            self.eat("tuple")
        };
        let mut arity = 1;
        if tuple && !rust {
            self.need("[")?;
        }
        self.need(ty)?;
        if tuple {
            while self.eat(",") {
                self.need(ty)?;
                arity += 1;
            }
            if !(2..=32).contains(&arity) {
                return Err(self.error());
            }
            self.need(if rust { ")" } else { "]" })?;
        }
        if rust {
            self.need("{")?;
        } else {
            self.need(":")?;
            self.need("NEWLINE")?;
            self.need("INDENT")?;
        }
        while if rust {
            self.eat("let")
        } else {
            self.peek() != "return"
        } {
            let paren = self.eat("(");
            let mut names = vec![self.name()?];
            while self.eat(",") {
                names.push(self.name()?);
            }
            if paren {
                self.need(")")?;
            }
            if rust && !paren && names.len() > 1 {
                return Err(self.error());
            }
            if names.len() == 1 && self.eat(":") {
                self.need(ty)?;
            }
            self.need("=")?;
            let values = if rust {
                self.expr(0, 0)?
            } else {
                self.series(0)?
            };
            if names.len() != values.len() {
                return Err(self.error());
            }
            self.need(if rust { ";" } else { "NEWLINE" })?;
            for (name, value) in names.into_iter().zip(values) {
                self.bind(name.clone(), value)?;
                // Allow only the exact finite check for the just-bound variable.
                if rust && self.peek() == "assert" {
                    for s in [
                        "assert",
                        "!",
                        "(",
                        &name,
                        ".",
                        "is_finite",
                        "(",
                        ")",
                        ")",
                        ";",
                    ] {
                        self.need(s)?;
                    }
                } else if !rust && self.peek() == "if" {
                    let lim = "1.7976931348623157e308";
                    for s in [
                        "if",
                        "not",
                        "-",
                        lim,
                        "<=",
                        &name,
                        "<=",
                        lim,
                        ":",
                        "raise",
                        "ArithmeticError",
                        "(",
                        "'NON_FINITE'",
                        ")",
                        "NEWLINE",
                    ] {
                        self.need(s)?;
                    }
                }
            }
        }
        let mut outputs = if rust {
            let explicit = self.eat("return");
            let output = self.expr(0, 0)?;
            if explicit {
                self.eat(";");
            }
            self.need("}")?;
            output
        } else {
            self.need("return")?;
            let output = self.series(0)?;
            self.need("NEWLINE")?;
            self.need("DEDENT")?;
            output
        };
        if !self.input.is_empty() || outputs.len() != arity {
            return Err(self.error());
        }
        // Repeated tuple members still need distinct public producer IDs.
        let mut seen = BTreeSet::new();
        for output in &mut outputs {
            if !seen.insert(output.clone()) {
                let one = self.add(Op::Constant(Value::Number(1.0)), vec![])?;
                *output = self.add(Op::Multiply, vec![output.clone(), one])?;
            }
        }
        Ok(Subgraph {
            id,
            version: 1,
            graph: Graph { nodes: self.nodes },
            output: outputs.remove(0),
            exports: outputs,
            stop: None,
        })
    }
}

fn harness(entry: &Subgraph) -> Graph {
    let mut main = vec![];
    let mut args = vec![];
    for n in &entry.graph.nodes {
        if let Op::Param { index, .. } = n.op {
            let id = format!("arg{index}");
            let mut arg = node(&id, Op::Constant(Value::Number(0.0)), vec![]);
            arg.label = n.label.clone();
            main.push(arg);
            args.push((index, id));
        }
    }
    // Canonical files sort node IDs lexically (n10 before n2). Ports are positional.
    args.sort_by_key(|(index, _)| *index);
    main.push(node(
        "call",
        Op::Call(entry.key()),
        args.into_iter().map(|(_, id)| id).collect(),
    ));
    main.push(node("result", Op::Display, vec!["call".into()]));
    for (index, id) in entry.exports.iter().enumerate() {
        let n = node(
            &format!("port{}", index + 1),
            Op::Port { id: id.clone() },
            vec!["call".into()],
        );
        main.push(node(
            &format!("result{}", index + 1),
            Op::Display,
            vec![n.id.clone()],
        ));
        main.push(n);
    }
    Graph { nodes: main }
}

pub fn import(src: &str, lang: Language) -> R<Project> {
    let stream = tokens::lex(src, lang)?;
    let keyword = if lang == Language::Rust { "fn" } else { "def" };
    let mut groups = stream.split(|s| s == keyword);
    if !groups.next().unwrap().is_empty() {
        return Err(reject("1:1"));
    }
    let mut pending = BTreeMap::new();
    let mut entry = None;
    let mut line = 1;
    for body in groups {
        let id = body.first().ok_or_else(|| reject("1:1"))?;
        if !tokens::identifier(id, lang) || pending.insert(id.as_str(), (body, line)).is_some() {
            return Err(reject(id));
        }
        if pending.len() > 64 {
            return Err(Diagnostic::new("LIMIT", "1:1"));
        }
        entry = Some(id.as_str());
        line += body.iter().filter(|x| *x == "NEWLINE").count();
    }
    let entry = entry.ok_or_else(|| reject("1:1"))?;
    let mut defs = BTreeMap::new();
    // Resolve declarations in dependency order, including forward references.
    while !pending.is_empty() {
        let key = *pending
            .iter()
            .find(|(_, (body, _))| {
                !body[1..]
                    .windows(2)
                    .any(|w| w[1] == "(" && pending.contains_key(w[0].as_str()))
            })
            .ok_or_else(|| Diagnostic::new("RECURSION", entry))?
            .0;
        let (input, line) = pending.remove(key).unwrap();
        let body = Body {
            input,
            line,
            lang,
            defs: &defs,
            values: BTreeMap::new(),
            nodes: vec![],
        }
        .definition()?;
        defs.insert(key.to_owned(), body);
    }
    let graph = harness(&defs[entry]);
    let meta = json!({"profile":"multi","name":entry});
    let project = Project {
        schema_version: 2,
        graph,
        subgraphs: defs.into_values().collect(),
        layout: BTreeMap::from([("converter".into(), meta)]),
    };
    validate_project(&project)?;
    Ok(project)
}

// Emit exclusively from the validated graph. Names in labels and metadata
// never become identifiers, and all argument/tuple slots keep their order.
pub fn emit(p: &Project, lang: Language) -> R<String> {
    let plan = validate_project(p)?;
    let rust = lang == Language::Rust;
    let ty = scalar(lang);
    let entry = p
        .graph
        .nodes
        .iter()
        .find(|n| n.id == "call")
        .and_then(|n| {
            if let Op::Call(k) = &n.op {
                Some(k)
            } else {
                None
            }
        })
        .ok_or_else(|| reject("main"))?;
    let mut bodies: Vec<_> = p.subgraphs.iter().collect();
    bodies.sort_by_key(|d| (d.key() == *entry, d.key()));
    let root = bodies.last().ok_or_else(|| reject("main"))?;
    let expected = harness(root);
    if expected.nodes.len() != p.graph.nodes.len() {
        return Err(reject("main"));
    }
    for e in expected.nodes {
        let n = p
            .graph
            .nodes
            .iter()
            .find(|n| n.id == e.id)
            .ok_or_else(|| reject("main"))?;
        if n.inputs != e.inputs
            || !n.after.is_empty()
            || (n.op != e.op
                && !matches!(
                    (&n.op, &e.op),
                    (
                        Op::Constant(Value::Number(_)),
                        Op::Constant(Value::Number(_))
                    )
                ))
        {
            return Err(reject(&n.id));
        }
    }
    let names: BTreeMap<_, _> = bodies
        .iter()
        .enumerate()
        .map(|(i, d)| {
            (
                d.key(),
                (
                    if d.key() == *entry {
                        "calculate".to_owned()
                    } else {
                        format!("helper{i}")
                    },
                    *d,
                ),
            )
        })
        .collect();
    let mut out = String::new();
    for d in bodies {
        if d.stop.is_some() || d.exports.len() > 31 {
            return Err(reject(&d.id));
        }
        let count = d
            .graph
            .nodes
            .iter()
            .filter(|n| matches!(n.op, Op::Param { .. }))
            .count();
        if count > 64 {
            return Err(reject(&d.id));
        }
        let args = (0..count)
            .map(|i| format!("arg{i}: {ty}"))
            .collect::<Vec<_>>()
            .join(", ");
        let ret = if d.exports.is_empty() {
            ty.to_owned()
        } else {
            let slots = vec![ty; 1 + d.exports.len()].join(", ");
            if rust {
                format!("({slots})")
            } else {
                format!("tuple[{slots}]")
            }
        };
        let name = &names[&d.key()].0;
        out.push_str(&if rust {
            format!("fn {name}({args}) -> {ret} {{\n")
        } else {
            format!("def {name}({args}) -> {ret}:\n")
        });
        let mut vars = BTreeMap::<String, String>::new();
        let mut ports = BTreeMap::new();
        for &i in plan.bodies[&d.key()].levels.iter().flatten() {
            let n = &d.graph.nodes[i];
            if !n.after.is_empty() {
                return Err(reject(&n.id));
            }
            let mut lhs = vec![format!("n{i}")];
            let inputs = n
                .inputs
                .iter()
                .map(|id| vars[id].as_str())
                .collect::<Vec<_>>();
            let rhs = match &n.op {
                Op::Constant(Value::Number(x)) => format!("{x:?}"),
                Op::Param {
                    index,
                    ty: Type::Number,
                    default: None,
                } => format!("arg{index}"),
                Op::Add | Op::Subtract | Op::Multiply | Op::Divide => {
                    let sign = match n.op {
                        Op::Add => '+',
                        Op::Subtract => '-',
                        Op::Multiply => '*',
                        _ => '/',
                    };
                    format!("{} {sign} {}", inputs[0], inputs[1])
                }
                Op::Call(target) => {
                    let (callee, def) = &names[target];
                    for (j, export) in def.exports.iter().enumerate() {
                        let variable = format!("n{i}_p{j}");
                        ports.insert((&n.id, export), variable.clone());
                        lhs.push(variable);
                    }
                    format!("{callee}({})", inputs.join(", "))
                }
                Op::Port { id } => {
                    let value = ports
                        .get(&(&n.inputs[0], id))
                        .ok_or_else(|| reject(&n.id))?;
                    vars.insert(n.id.clone(), value.clone());
                    continue;
                }
                _ => return Err(reject(&n.id)),
            };
            vars.insert(n.id.clone(), lhs[0].clone());
            let target = if lhs.len() == 1 && rust {
                format!("{}: f64", lhs[0])
            } else if lhs.len() == 1 {
                lhs[0].clone()
            } else {
                format!("({})", lhs.join(", "))
            };
            out.push_str(&if rust {
                format!("    let {target} = {rhs};\n")
            } else {
                format!("    {target} = {rhs}\n")
            });
            if !matches!(n.op, Op::Constant(_) | Op::Call(_)) {
                for var in lhs {
                    out.push_str(&if rust {format!("    assert!({var}.is_finite());\n")}
                        else{format!("    if not -1.7976931348623157e308 <= {var} <= 1.7976931348623157e308: raise ArithmeticError('NON_FINITE')\n")});
                }
            }
        }
        let values = std::iter::once(&d.output)
            .chain(&d.exports)
            .map(|id| vars[id].as_str())
            .collect::<Vec<_>>();
        let result = if values.len() == 1 {
            values[0].to_owned()
        } else {
            format!("({})", values.join(", "))
        };
        out.push_str(&if rust {
            format!("    {result}\n}}\n\n")
        } else {
            format!("    return {result}\n\n")
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::*;
    const PY: &str = "def scale(x: float) -> tuple[float, float]:\n    return x * 2.0, x + 1.0\n\ndef measure(x: float) -> float:\n    a, b = scale(x)\n    return a + b\n";
    const RS: &str = "fn scale(x: f64) -> (f64, f64) { (x * 2.0, x + 1.0) } fn measure(x: f64) -> f64 { let (a,b) = scale(x); a + b }";

    #[test]
    fn calls_and_ports_roundtrip() {
        for (src, lang) in [(PY, Python), (RS, Rust)] {
            let p = crate::import(src, lang).unwrap();
            assert_eq!(p.subgraphs.len(), 2);
            for language in [Python, Rust] {
                let code = crate::emit(&p, language).unwrap();
                let again = crate::import(&code, language).unwrap();
                let entry = again
                    .subgraphs
                    .iter()
                    .find(|d| d.id == "calculate")
                    .unwrap();
                assert!(
                    entry
                        .graph
                        .nodes
                        .iter()
                        .any(|n| matches!(n.op, Op::Port { .. }))
                );
            }
        }
    }
    #[test]
    fn canonical_order_preserves_numeric_parameter_slots_and_rust_annotations() {
        let params = (0..12)
            .map(|i| format!("x{i}:f64"))
            .collect::<Vec<_>>()
            .join(",");
        let src = format!("fn pair({params})->(f64,f64){{let unused=1.0+2.0;(x2,x10)}}");
        let p = import(&src, Rust).unwrap();
        let canonical = Project::read(&p.to_v2_bytes().unwrap()).unwrap();
        let rust = emit(&canonical, Rust).unwrap();
        for line in rust.lines().filter(|l| l.trim_start().starts_with("let ")) {
            assert!(line.contains(": f64 = "), "{line}");
        }
        let parsed = crate::import(&rust, Rust).unwrap();
        let d = &parsed.subgraphs[0];
        for (id, slot) in [(&d.output, 2), (&d.exports[0], 10)] {
            assert!(
                d.graph
                    .nodes
                    .iter()
                    .any(|n| n.id == *id && matches!(n.op,Op::Param{index,..} if index==slot))
            );
        }
    }

    #[test]
    fn tuple_entry_and_unsupported_edits() {
        let mut p = import("fn pair(x:f64)->(f64,f64){(x,x)}", Rust).unwrap();
        assert_eq!(
            p.graph.nodes.iter().filter(|n| n.op == Op::Display).count(),
            2
        );
        p.graph
            .nodes
            .iter_mut()
            .find(|n| n.id == "result1")
            .unwrap()
            .inputs = vec!["call".into()];
        assert!(emit(&p, Python).is_err());
    }
    #[test]
    fn reject_cycles_unknown_calls_and_bad_unpack() {
        assert!(import(&PY.replace("a, b =", "a ="), Python).is_err());
        assert!(import(&RS.replace("= scale(x)", "= missing(x)"), Rust).is_err());
        assert!(import("fn a(x:f64)->f64{b(x)} fn b(x:f64)->f64{a(x)}", Rust).is_err());
    }
}

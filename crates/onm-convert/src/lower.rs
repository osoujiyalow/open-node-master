//! Resolve names and scalar types before publishing a complete v2 project.
use crate::{Expr, Function, Kind, Language, Ty};
use onm_core::{Diagnostic, Graph, Node, Op, Project, Subgraph, Type, Value, validate_project};
use serde_json::json;
use std::collections::BTreeMap;

impl Ty {
    fn graph_type(self) -> Type {
        if self == Ty::Bool {
            Type::Bool
        } else {
            Type::Number
        }
    }
    fn tag(self) -> &'static str {
        match self {
            Ty::Bool => "bool",
            Ty::I32 => "i32",
            Ty::I8 => "i8",
            Ty::F64 | Ty::Int => "f64",
        }
    }
    fn fits(self, n: i128) -> bool {
        match self {
            Ty::I8 => i8::try_from(n).is_ok(),
            Ty::I32 => i32::try_from(n).is_ok(),
            Ty::Int => n.unsigned_abs() <= 1 << 53,
            _ => false,
        }
    }
}
#[derive(Clone)]
struct Wire {
    id: String,
    ty: Ty,
    integer: Option<i128>,
}
struct Builder {
    language: Language,
    graph: Graph,
    symbols: BTreeMap<String, Wire>,
    types: BTreeMap<String, &'static str>,
    positions: BTreeMap<String, [usize; 2]>,
}

fn node(id: &str, label: &str, op: Op, inputs: Vec<String>) -> Node {
    Node {
        id: id.into(),
        label: label.into(),
        op,
        inputs,
        after: vec![],
    }
}
fn diag(code: &'static str, e: &Expr) -> Diagnostic {
    Diagnostic::new(code, &format!("{}:{}", e.line, e.col))
}

impl Builder {
    fn bind(&mut self, name: String, w: Wire, loc: &str) -> Result<(), Diagnostic> {
        if self.symbols.insert(name, w).is_some() {
            return Err(Diagnostic::new("SOURCE_TYPE", loc));
        }
        Ok(())
    }
    fn expr(&mut self, e: &Expr, hint: Option<Ty>, depth: usize) -> Result<Wire, Diagnostic> {
        let invalid = || diag("SOURCE_TYPE", e);
        if depth > 48 || self.graph.nodes.len() >= 1024 {
            return Err(diag("LIMIT", e));
        }
        let (op, inputs, ty, integer) = match &e.kind {
            Kind::Var(name) => return self.symbols.get(name).cloned().ok_or_else(invalid),
            Kind::Bool(v) => (Op::Constant(Value::Bool(*v)), vec![], Ty::Bool, None),
            Kind::Num(n) if n.is_finite() => {
                (Op::Constant(Value::Number(*n)), vec![], Ty::F64, None)
            }
            Kind::Num(_) => return Err(invalid()),
            Kind::Int(n) => {
                let ty = if self.language == Language::Python {
                    Ty::Int
                } else {
                    hint.unwrap_or(Ty::I32)
                };
                if !ty.fits(*n as i128) {
                    return Err(diag("INTEGER_RANGE", e));
                }
                (
                    Op::Constant(Value::Number(*n as f64)),
                    vec![],
                    ty,
                    Some(*n as i128),
                )
            }
            Kind::Binary(c, left, right) => {
                let expected = if *c == '>' { None } else { hint };
                let a = self.expr(left, expected, depth + 1)?;
                let b = self.expr(right, Some(a.ty), depth + 1)?;
                let op = match c {
                    '+' => Op::Add,
                    '-' => Op::Subtract,
                    '*' => Op::Multiply,
                    '/' => Op::Divide,
                    '>' => Op::Greater,
                    _ => return Err(diag("UNSUPPORTED", e)),
                };
                if a.ty == Ty::Bool
                    || b.ty == Ty::Bool
                    || self.language == Language::Rust && a.ty != b.ty
                {
                    return Err(invalid());
                }
                let (ty, value) = if *c == '>' {
                    (Ty::Bool, None)
                } else if a.ty == Ty::F64
                    || b.ty == Ty::F64
                    || (*c == '/' && self.language == Language::Python)
                {
                    (Ty::F64, None)
                } else {
                    // ONM's numeric wires are binary64. Never turn unknown integer overflow
                    // or Rust truncating division into unchecked floating-point arithmetic.
                    let (Some(x), Some(y)) = (a.integer, b.integer) else {
                        return Err(diag("INTEGER_RANGE", e));
                    };
                    let n = match c {
                        '+' => x + y,
                        '-' => x - y,
                        '*' => x * y,
                        _ => return Err(diag("UNSUPPORTED", e)),
                    };
                    if !a.ty.fits(n) {
                        return Err(diag("INTEGER_RANGE", e));
                    }
                    (a.ty, Some(n))
                };
                (op, vec![a.id, b.id], ty, value)
            }
        };
        if self.graph.nodes.len() >= 1024 {
            return Err(diag("LIMIT", e));
        }
        let id = format!("n{}", self.graph.nodes.len());
        self.graph.nodes.push(node(&id, "", op, inputs));
        self.positions.insert(id.clone(), [e.line, e.col]);
        self.types.insert(id.clone(), ty.tag());
        Ok(Wire { id, ty, integer })
    }
    fn typed(&mut self, e: &Expr, hint: Option<Ty>) -> Result<Wire, Diagnostic> {
        let w = self.expr(e, hint, 0)?;
        if let Some(t) = hint {
            if w.ty != t && !(self.language == Language::Python && t == Ty::F64 && w.ty == Ty::Int)
            {
                return Err(diag("SOURCE_TYPE", e));
            }
        }
        Ok(w)
    }
}

pub fn lower(f: Function, language: Language) -> Result<Project, Diagnostic> {
    if f.params.len() > 64 || f.bindings.len() > 512 {
        return Err(Diagnostic::new("LIMIT", "1:1"));
    }
    let mut b = Builder {
        language,
        graph: Graph { nodes: vec![] },
        symbols: BTreeMap::new(),
        types: BTreeMap::new(),
        positions: BTreeMap::new(),
    };
    let mut main = Graph { nodes: vec![] };
    let mut args = vec![];
    for (index, (name, ty)) in f.params.into_iter().enumerate() {
        if ty == Ty::Int {
            return Err(Diagnostic::new("SOURCE_TYPE", "1:1"));
        }
        let id = format!("p{index}");
        let arg = format!("arg{index}");
        let sample = if ty == Ty::Bool {
            Value::Bool(false)
        } else {
            Value::Number(0.0)
        };
        main.nodes
            .push(node(&arg, &name, Op::Constant(sample), vec![]));
        args.push(arg);
        b.graph.nodes.push(node(
            &id,
            &name,
            Op::Param {
                index,
                ty: ty.graph_type(),
                default: None,
            },
            vec![],
        ));
        b.types.insert(id.clone(), ty.tag());
        b.bind(
            name,
            Wire {
                id,
                ty,
                integer: None,
            },
            "1:1",
        )?;
    }
    for (name, hint, expr) in f.bindings {
        let wire = b.typed(&expr, hint)?;
        if let Some(last) = b.graph.nodes.last_mut() {
            if last.id == wire.id && last.label.is_empty() {
                last.label = name.clone()
            }
        }
        b.bind(name, wire, &format!("{}:{}", expr.line, expr.col))?;
    }
    let result = b.typed(&f.result, f.ret)?;
    let body = Subgraph {
        id: "function".into(),
        version: 1,
        graph: b.graph,
        output: result.id,
        exports: vec![],
        stop: None,
    };
    main.nodes
        .push(node("call", &f.name, Op::Call(body.key()), args));
    main.nodes.push(node(
        "result",
        "結果 / Result",
        Op::Display,
        vec!["call".into()],
    ));
    let meta = json!({"name":f.name,"types":b.types,"positions":b.positions,"language":format!("{language:?}")});
    let project = Project {
        schema_version: 2,
        graph: main,
        subgraphs: vec![body],
        layout: BTreeMap::from([("converter".into(), meta)]),
    };
    validate_project(&project)?;
    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Language::{Python, Rust},
        emit, import,
    };

    #[test]
    fn preserve_source_positions_and_typed_integer_identity() {
        let p = import("fn id(x: i32) -> i32 { x }", Rust).unwrap();
        assert_eq!(p.subgraphs[0].output, "p0");
        assert_eq!(p.layout["converter"]["types"]["p0"], "i32");
        assert!(emit(&p, Rust).unwrap().contains("arg0: i32) -> i32"));
        let p = import("値 = 2 + 3\nprint(値)", Python).unwrap();
        let body = &p.subgraphs[0];
        assert_eq!(body.graph.nodes[2].op, Op::Add);
        assert_eq!(body.graph.nodes[2].label, "値");
        assert_eq!(p.layout["converter"]["positions"]["n0"], json!([1, 5]));
        let bytes = p.to_v2_bytes().unwrap();
        assert_eq!(Project::read(&bytes).unwrap().layout, p.layout);
    }

    #[test]
    fn reject_unrepresentable_operations_and_unresolved_types() {
        for (source, lang, code) in [
            ("9007199254740992 + 1", Python, "INTEGER_RANGE"),
            ("9007199254740993 - 1", Python, "INTEGER_RANGE"),
            ("fn sum() -> i8 { 127 + 1 }", Rust, "INTEGER_RANGE"),
            ("fn sum(x:i32)->i32 { x + 1 }", Rust, "INTEGER_RANGE"),
            ("fn trunc()->i32{ 5 / 2 }", Rust, "UNSUPPORTED"),
            ("fn test(x:f64)->bool { x }", Rust, "SOURCE_TYPE"),
            (
                "def f(x: float) -> float:\n    return x + missing",
                Python,
                "SOURCE_TYPE",
            ),
            ("True + 1", Python, "SOURCE_TYPE"),
        ] {
            let err = import(source, lang).unwrap_err();
            assert_eq!(err.code, code, "{source}");
            assert!(err.node.contains(':'));
        }
    }

    #[test]
    fn comparison_and_repeated_inputs_are_wired() {
        let p = import(
            "def compare(x: float) -> bool:\n    product = x * x\n    return product > 1",
            Python,
        )
        .unwrap();
        let body = &p.subgraphs[0];
        assert_eq!(body.graph.nodes[1].inputs, ["p0", "p0"]);
        assert_eq!(p.layout["converter"]["types"][&body.output], "bool");
        for lang in [Python, Rust] {
            let output = emit(&p, lang).unwrap();
            let again = import(&output, lang).unwrap();
            assert_eq!(
                again.subgraphs[0].graph.nodes.last().unwrap().op,
                Op::Greater
            );
        }
    }
}

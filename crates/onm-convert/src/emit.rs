//! Emit expressions in validated dataflow order. All identifiers are generated:
//! user labels, graph IDs, layout and imported source never become source text.
use crate::{Language, Ty};
use onm_core::{Diagnostic, Graph, Op, Plan, Program, Project, Type, Value, validate_project};
use serde_json::{Map, Value as Json};
use std::{collections::BTreeMap, fmt::Write};

fn unsupported(id: &str) -> Diagnostic {
    Diagnostic::new("UNSUPPORTED", id)
}

fn type_error(id: &str) -> Diagnostic {
    Diagnostic::new("SOURCE_TYPE", id)
}

struct Body<'a> {
    graph: &'a Graph,
    plan: &'a Plan,
    output: &'a str,
    types: Option<&'a Map<String, Json>>,
    samples: Vec<&'a Value>,
}

// Only the importer’s exact argument/Call/Display harness may be stripped.
// An ordinary flat graph is emitted as a zero-argument function.
fn body<'a>(p: &'a Project, program: &'a Program) -> Result<Body<'a>, Diagnostic> {
    let nodes = &p.graph.nodes;
    let mut displays = nodes.iter().filter(|n| n.op == Op::Display);
    let display = displays.next().ok_or_else(|| unsupported("main"))?;
    if let Some(extra) = displays.next() {
        return Err(unsupported(&extra.id));
    }
    if p.subgraphs.is_empty() {
        if p.layout.contains_key("converter") {
            return Err(type_error("converter"));
        }
        return Ok(Body {
            graph: &p.graph,
            plan: &program.main,
            output: &display.inputs[0],
            types: None,
            samples: vec![],
        });
    }
    let [function] = p.subgraphs.as_slice() else {
        return Err(unsupported("subgraphs"));
    };
    let key = function.key();
    let call = nodes
        .iter()
        .find(|n| n.id == "call")
        .ok_or_else(|| unsupported("call"))?;
    if key.id != "function"
        || key.version != 1
        || function.stop.is_some()
        || !function.exports.is_empty()
        || display.id != "result"
        || display.inputs != ["call"]
        || call.op != Op::Call(key.clone())
        || nodes.len() != call.inputs.len() + 2
        || nodes.iter().any(|n| !n.after.is_empty())
    {
        return Err(unsupported(&function.id));
    }
    let by_id: BTreeMap<_, _> = nodes.iter().map(|n| (&n.id, &n.op)).collect();
    let mut samples = Vec::new();
    for (index, id) in call.inputs.iter().enumerate() {
        let Op::Constant(value) = by_id[id] else {
            return Err(unsupported(id));
        };
        if *id != format!("arg{index}") {
            return Err(unsupported(id));
        }
        samples.push(value);
    }
    let types = p
        .layout
        .get("converter")
        .and_then(|v| v["types"].as_object())
        .ok_or_else(|| type_error("converter"))?;
    Ok(Body {
        graph: &function.graph,
        plan: &program.bodies[&key],
        output: &function.output,
        types: Some(types),
        samples,
    })
}

fn spelling(ty: Ty, lang: Language) -> &'static str {
    match (ty, lang) {
        (Ty::F64, Language::Rust) => "f64",
        (Ty::F64, Language::Python) => "float",
        (Ty::Bool, _) => "bool",
        (Ty::I8, Language::Rust) => "i8",
        (Ty::I32, Language::Rust) => "i32",
        (Ty::I8 | Ty::I32, Language::Python) => "int",
        (Ty::Int, _) => unreachable!("only concrete types reach emission"),
    }
}

fn bounds(ty: Ty) -> Option<(i64, i64)> {
    match ty {
        Ty::I8 => Some((-128, 127)),
        Ty::I32 => Some((-2147483648, 2147483647)),
        _ => None,
    }
}

fn integer(x: f64, ty: Ty, id: &str) -> Result<i64, Diagnostic> {
    let (lo, hi) = bounds(ty).ok_or_else(|| type_error(id))?;
    if x.fract() != 0.0 || x < lo as f64 || x > hi as f64 {
        return Err(type_error(id));
    }
    Ok(x as i64)
}

struct Binding {
    name: String,
    ty: Ty,
    // Integer arithmetic must be statically representable by the ONM numeric IR.
    known: Option<i64>,
}

fn binary(
    op: &Op,
    id: &str,
    a: &Binding,
    b: &Binding,
    ty: Ty,
    lang: Language,
) -> Result<(String, Option<i64>), Diagnostic> {
    if a.ty != b.ty || a.ty == Ty::Bool || ty != if *op == Op::Greater { Ty::Bool } else { a.ty } {
        return Err(type_error(id));
    }
    let (x, y) = (&a.name, &b.name);
    let (sign, checked) = match op {
        Op::Greater => return Ok((format!("{x} > {y}"), None)),
        Op::Add => ("+", "checked_add"),
        Op::Subtract => ("-", "checked_sub"),
        Op::Multiply => ("*", "checked_mul"),
        Op::Divide if ty == Ty::F64 => ("/", ""),
        _ => return Err(unsupported(id)),
    };
    if ty == Ty::F64 {
        return Ok((format!("{x} {sign} {y}"), None));
    }
    let (Some(left), Some(right)) = (a.known, b.known) else {
        return Err(type_error(id));
    };
    // Both operands fit i32, so the intermediate always fits i64.
    let value = match op {
        Op::Add => left + right,
        Op::Subtract => left - right,
        _ => left * right,
    };
    let (lo, hi) = bounds(ty).ok_or_else(|| type_error(id))?;
    if !(lo..=hi).contains(&value) {
        return Err(type_error(id));
    }
    let expr = match lang {
        Language::Python => format!("{x} {sign} {y}"),
        Language::Rust => format!("{x}.{checked}({y}).expect(\"overflow\")"),
    };
    Ok((expr, Some(value)))
}

fn guard(out: &mut String, name: &str, ty: Ty, lang: Language, param: bool) {
    match (lang, ty) {
        (Language::Python, Ty::F64) => writeln!(out,
            "    if not -1.7976931348623157e308 <= {name} <= 1.7976931348623157e308: raise ArithmeticError('NON_FINITE')"
        ).unwrap(),
        (Language::Rust, Ty::F64) => writeln!(out,"    assert!({name}.is_finite());").unwrap(),
        (Language::Python, Ty::I8 | Ty::I32) => {
            let (lo,hi) = bounds(ty).unwrap();
            if param {
                writeln!(out,"    if type({name}) is not int: raise TypeError('SOURCE_TYPE')").unwrap();
            }
            writeln!(out,"    if not {lo} <= {name} <= {hi}: raise OverflowError('OVERFLOW')").unwrap();
        }
        _ => {}
    }
}

pub fn emit(project: &Project, lang: Language) -> Result<String, Diagnostic> {
    let program = validate_project(project)?;
    let body = body(project, &program)?;
    let mut args = vec![String::new(); body.samples.len()];
    let mut bindings: BTreeMap<&str, Binding> = BTreeMap::new();
    let mut lines = String::new();
    for &i in body.plan.levels.iter().flatten() {
        let n = &body.graph.nodes[i];
        let id = n.id.as_str();
        if n.op == Op::Display && body.types.is_none() {
            continue;
        }
        let ty = match body.types {
            Some(types) if types.contains_key(id) => match types.get(id).and_then(Json::as_str) {
                Some("f64") => Ty::F64,
                Some("bool") => Ty::Bool,
                Some("i8") => Ty::I8,
                Some("i32") => Ty::I32,
                _ => return Err(type_error(id)),
            },
            // A newly drawn node has no source annotation. It can only represent
            // ONM's native scalar types. Never invent a fixed-width integer.
            Some(_) if matches!(n.op, Op::Param { .. }) => return Err(type_error(id)),
            _ if matches!(n.op, Op::Greater | Op::Constant(Value::Bool(_))) => Ty::Bool,
            _ => Ty::F64,
        };
        let name = format!("n{}", bindings.len());
        let target = spelling(ty, lang);
        let (expr, known) = match &n.op {
            Op::Param {
                index,
                ty: input,
                default: None,
            } => {
                let sample = body.samples.get(*index).ok_or_else(|| unsupported(id))?;
                match (input, ty, sample) {
                    (Type::Number, Ty::F64, Value::Number(_))
                    | (Type::Bool, Ty::Bool, Value::Bool(_)) => (),
                    (Type::Number, Ty::I8 | Ty::I32, Value::Number(x)) => {
                        integer(*x, ty, id)?;
                    }
                    _ => return Err(type_error(id)),
                }
                args[*index] = format!("arg{index}: {target}");
                (format!("arg{index}"), None)
            }
            Op::Constant(Value::Number(x)) if ty == Ty::F64 => (format!("{x:?}"), None),
            Op::Constant(Value::Number(x)) => {
                let value = integer(*x, ty, id)?;
                (value.to_string(), Some(value))
            }
            Op::Constant(Value::Bool(x)) if ty == Ty::Bool => {
                let literal = match (lang, x) {
                    (Language::Python, true) => "True",
                    (Language::Python, false) => "False",
                    (Language::Rust, true) => "true",
                    (Language::Rust, false) => "false",
                };
                (literal.to_owned(), None)
            }
            Op::Constant(Value::Bool(_)) => return Err(type_error(id)),
            Op::Add | Op::Subtract | Op::Multiply | Op::Divide | Op::Greater => {
                let input = |j: usize| {
                    bindings
                        .get(n.inputs[j].as_str())
                        .ok_or_else(|| unsupported(id))
                };
                binary(&n.op, id, input(0)?, input(1)?, ty, lang)?
            }
            _ => return Err(unsupported(id)),
        };
        match lang {
            Language::Python => writeln!(lines, "    {name} = {expr}"),
            Language::Rust => writeln!(lines, "    let {name}: {target} = {expr};"),
        }
        .unwrap();
        if !matches!(n.op, Op::Constant(_)) {
            guard(
                &mut lines,
                &name,
                ty,
                lang,
                matches!(n.op, Op::Param { .. }),
            );
        }
        bindings.insert(id, Binding { name, ty, known });
    }
    let output = bindings
        .get(body.output)
        .ok_or_else(|| unsupported(body.output))?;
    let result = spelling(output.ty, lang);
    let args = args.join(", ");
    let value = &output.name;
    Ok(match lang {
        Language::Python => {
            format!("def calculate({args}) -> {result}:\n{lines}    return {value}\n")
        }
        Language::Rust => format!("fn calculate({args}) -> {result} {{\n{lines}    {value}\n}}\n"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Language::{Python, Rust},
        import,
    };
    use serde_json::json;

    fn flat() -> Project {
        Project::read(
            br#"{"schema_version":1,"graph":{"nodes":[
            {"id":"screen","op":"display","inputs":["ordered"]},
            {"id":"ordered","op":"greater","inputs":["ratio","a"]},
            {"id":"ratio","op":"divide","inputs":["a","b"]},
            {"id":"b","op":{"constant":-0.0}},
            {"id":"a","op":{"constant":1.25}}
        ]}}"#,
        )
        .unwrap()
    }

    #[test]
    fn flat_graph_preserves_order_signed_zero_and_boolean_result() {
        let mut p = flat();
        for lang in [Python, Rust] {
            let source = emit(&p, lang).unwrap();
            assert!(source.contains("calculate() -> bool"));
            assert!(source.contains("-0.0"));
            assert!(source.contains("n0 / n1"));
            assert!(source.contains("n2 > n0"));
            assert!(source.contains(if lang == Python {
                "NON_FINITE"
            } else {
                "is_finite()"
            }));
            import(&source, lang).unwrap();
            p.graph.nodes.reverse();
            assert_eq!(source, emit(&p, lang).unwrap());
        }
    }

    #[test]
    fn only_synthetic_names_are_interpolated() {
        let mut p = import("fn approved(x: f64) -> f64 { x * 2.0 - 1.0 }", Rust).unwrap();
        p.layout.get_mut("converter").unwrap()["name"] = json!("INJECTED");
        for n in &mut p.subgraphs[0].graph.nodes {
            n.label = "INJECTED\nreturn 3.0".into();
        }
        for lang in [Rust, Python] {
            let source = emit(&p, lang).unwrap();
            assert!(!source.contains("INJECTED"));
            assert!(source.contains("calculate(arg0:"));
            let roundtrip = import(&source, lang).unwrap();
            assert_eq!(roundtrip.subgraphs[0].graph.nodes.len(), 5);
        }
        let mut p = flat();
        let payload = "INJECTED\nprint(0)";
        p.graph.nodes[4].id = payload.into();
        p.graph.nodes[1].inputs[1] = payload.into();
        p.graph.nodes[2].inputs[0] = payload.into();
        assert!(!emit(&p, Python).unwrap().contains("INJECTED"));
    }

    #[test]
    fn machine_width_guards_survive_rust_roundtrip() {
        for (ty, guard) in [
            ("i8", "-128 <= n2 <= 127"),
            ("i32", "-2147483648 <= n2 <= 2147483647"),
        ] {
            let p = import(&format!("fn sum() -> {ty} {{ 60 + 67 }}"), Rust).unwrap();
            let py = emit(&p, Python).unwrap();
            assert!(py.contains(guard));
            assert!(py.contains("raise OverflowError"));
            let rs = emit(&p, Rust).unwrap();
            assert!(rs.contains(".checked_add(n1).expect(\"overflow\")"));
            assert_eq!(emit(&import(&rs, Rust).unwrap(), Rust).unwrap(), rs);
        }
    }

    #[test]
    fn mismatched_annotations_and_modified_harness_fail_closed() {
        let p = import("fn sum() -> i8 { 60 + 67 }", Rust).unwrap();
        let mut q = p.clone();
        q.subgraphs[0].graph.nodes[0].op = Op::Constant(Value::Number(61.0));
        assert_eq!(emit(&q, Python).unwrap_err().code, "SOURCE_TYPE");
        q = p.clone();
        q.layout.get_mut("converter").unwrap()["types"]["n1"] = json!("f64");
        assert_eq!(emit(&q, Rust).unwrap_err().code, "SOURCE_TYPE");
        q = p.clone();
        q.layout.clear();
        assert_eq!(emit(&q, Rust).unwrap_err().code, "SOURCE_TYPE");
        q = p;
        q.graph.nodes.push(flat().graph.nodes[4].clone());
        assert_eq!(emit(&q, Rust).unwrap_err().code, "UNSUPPORTED");
    }

    #[test]
    fn export_a_newly_wired_native_node() {
        let mut p = import("fn scale(x:f64)->f64{x}", Rust).unwrap();
        let g = &mut p.subgraphs[0];
        g.graph.nodes.push(onm_core::Node {
            id: "added".into(),
            label: String::new(),
            op: Op::Add,
            inputs: vec!["p0".into(), "p0".into()],
            after: vec![],
        });
        g.output = "added".into();
        assert!(emit(&p, Python).unwrap().contains("n0 + n0"));
    }

    #[test]
    fn refuse_incomplete_graphs_and_extra_displays() {
        let mut p = flat();
        p.graph.nodes[2].inputs.clear();
        assert_eq!(emit(&p, Python).unwrap_err().code, "ARITY");
        p = flat();
        let mut extra = p.graph.nodes[0].clone();
        extra.id = "second".into();
        p.graph.nodes.push(extra);
        assert_eq!(emit(&p, Rust).unwrap_err().code, "UNSUPPORTED");
    }
}

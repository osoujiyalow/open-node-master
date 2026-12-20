#![forbid(unsafe_code)]
use onm_core::{Diagnostic, Project};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Python,
    Rust,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ty {
    F64,
    I32,
    I8,
    Bool,
    Int,
}
#[derive(Debug, PartialEq)]
pub(crate) struct Function {
    pub name: String,
    pub params: Vec<(String, Ty)>,
    pub ret: Option<Ty>,
    pub bindings: Vec<(String, Option<Ty>, Expr)>,
    pub result: Expr,
}
#[derive(Debug, PartialEq)]
pub(crate) struct Expr {
    pub line: usize,
    pub col: usize,
    pub kind: Kind,
}
#[derive(Debug, PartialEq)]
pub(crate) enum Kind {
    Num(f64),
    Int(i64),
    Bool(bool),
    Var(String),
    Binary(char, Box<Expr>, Box<Expr>),
}
mod branch;
mod data;
mod emit;
mod loops;
mod multi;
mod python;
mod rust;
mod targets;
mod tokens;
pub use targets::{languages, resolve};
mod lower;

/// Parse a strict source subset without invoking a compiler or interpreter.
pub fn import(source: &str, language: Language) -> Result<Project, Diagnostic> {
    if source.len() > 65536 {
        return Err(Diagnostic::new("LIMIT", "1:1"));
    }
    let source = source
        .strip_prefix('\u{feff}')
        .unwrap_or(source)
        .replace("\r\n", "\n");
    if source.contains(['\0', '\r']) {
        return Err(Diagnostic::new("SYNTAX", "1:1"));
    }
    // Retain scalar diagnostics and the exact checks recognized by Phase 7.
    // Classify extended syntax using tokens, never substrings in labels or comments.
    let parsed = match language {
        Language::Python => python::parse(&source),
        Language::Rust => rust::parse(&source),
    };
    let project = match parsed {
        Ok(f) => lower::lower(f, language)?,
        Err(original) => {
            let tokens = tokens::lex(&source, language)?;
            let has = |word: &str| tokens.iter().any(|t| t == word);
            let functions = tokens
                .iter()
                .filter(|t| matches!(t.as_str(), "def" | "fn"))
                .count();
            let tuple = tokens
                .windows(2)
                .any(|w| w[0] == "->" && matches!(w[1].as_str(), "tuple" | "("));
            let parser = if functions > 1 || tuple {
                multi::import
            } else if has("for") || has("while") {
                loops::import
            } else if has("match") || has("if") {
                branch::import
            } else if has("[") || tokens.iter().any(|t| t.starts_with(['"', '\''])) {
                data::import
            } else {
                return Err(original);
            };
            parser(&source, language)?
        }
    };
    if project.subgraphs.len() > 256
        || std::iter::once(&project.graph)
            .chain(project.subgraphs.iter().map(|g| &g.graph))
            .any(|g| {
                g.nodes.len() > 1024
                    || g.nodes
                        .iter()
                        .map(|n| n.inputs.len() + n.after.len())
                        .sum::<usize>()
                        > 4096
            })
    {
        return Err(Diagnostic::new("LIMIT", "1:1"));
    }
    onm_core::validate_project(&project)?;
    Ok(project)
}

/// Metadata chooses the adapter, never the generated text. Each adapter
/// independently checks the current graph and rejects unrepresentable edits.
pub fn emit(project: &Project, language: Language) -> Result<String, Diagnostic> {
    onm_core::validate_project(project)?;
    let profile = project
        .layout
        .get("converter")
        .and_then(|v| v.get("profile"));
    let emitter = match profile {
        // A native text/array diagram may have been drawn directly in the
        // editor. The data adapter checks the entire shape, including outputs.
        None if project.subgraphs.is_empty()
            && project.graph.nodes.iter().any(|n| {
                matches!(
                    n.op,
                    onm_core::Op::Constant(onm_core::Value::Text(_) | onm_core::Value::Array(_))
                )
            }) =>
        {
            data::emit
        }
        None => emit::emit,
        Some(v) => match v.as_str() {
            Some("branch") => branch::emit,
            Some("data") => data::emit,
            Some("multi") => multi::emit,
            Some("loops") => loops::emit,
            _ => return Err(Diagnostic::new("UNSUPPORTED", "converter.profile")),
        },
    };
    emitter(project, language)
}

#[cfg(test)]
mod routing {
    use super::*;
    use Language::*;
    #[test]
    fn ignore_control_words_inside_literals_and_comments() {
        let p = import(
            "def f() -> str:\n    # if for while\n    return \"while\" + \"match\"",
            Python,
        )
        .unwrap();
        assert_eq!(p.layout["converter"]["profile"], "data");
        let mut native = p;
        native.layout.clear();
        let text = emit(&native, Rust).unwrap();
        assert!(text.contains("String::from(\"while\")"));
        assert_eq!(import(&text, Rust).unwrap().graph, native.graph);
    }

    #[test]
    fn reject_unrecognized_metadata() {
        let mut p = import("2+3", Python).unwrap();
        p.layout.get_mut("converter").unwrap()["profile"] = serde_json::json!("external");
        assert_eq!(emit(&p, Rust).unwrap_err().code, "UNSUPPORTED");
    }

    #[test]
    fn partial_source_cannot_crash_the_converter() {
        for (lang, source) in [
            (
                Python,
                include_str!("../../../examples/conversion/commands.py"),
            ),
            (
                Rust,
                include_str!("../../../examples/conversion/accumulate.rs"),
            ),
            (Rust, include_str!("../../../examples/conversion/utf8.rs")),
            (
                Python,
                include_str!("../../../examples/conversion/measure.py"),
            ),
        ] {
            import(source, lang).unwrap();
            for (i, _) in source.char_indices() {
                let _ = import(&source[..i], lang);
            }
        }
    }
}

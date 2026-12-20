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
mod emit;
mod python;
mod rust;
pub use emit::emit;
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
    let function = match language {
        Language::Python => python::parse(&source)?,
        Language::Rust => rust::parse(&source)?,
    };
    lower::lower(function, language)
}

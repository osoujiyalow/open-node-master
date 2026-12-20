use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    #[serde(default)]
    pub label: String,
    pub op: Op,
    /// Producer IDs in port order. Every operation currently has one output.
    #[serde(default)]
    pub inputs: Vec<String>,
    /// Completion prerequisites without a value connection.
    #[serde(default)]
    pub after: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    Constant(Value),
    Add,
    Multiply,
    Divide,
    Greater,
    Concat,
    Length,
    ByteLength,
    Case {
        #[serde(deserialize_with = "crate::project::unique_map")]
        arms: BTreeMap<String, Value>,
        default: Value,
    },
    Display,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Number(f64),
    Bool(bool),
    Text(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Number,
    Bool,
    Text,
}
impl Value {
    pub fn ty(&self) -> Type {
        match self {
            Self::Number(_) => Type::Number,
            Self::Text(_) => Type::Text,
            Self::Bool(_) => Type::Bool,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub node: String,
}
impl Diagnostic {
    pub fn new(code: &'static str, node: &str) -> Self {
        Self {
            code,
            node: node.into(),
        }
    }
}

/// A validated schedule of indices into the original graph.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub levels: Vec<Vec<usize>>,
}

mod ports;
pub use ports::{Direction, PortDecl, PortSignature, declare_ports};
mod bind;
pub use bind::bind_implementation;
mod overload;
pub use overload::select_implementation;

use crate::{Diagnostic, Graph, GraphRef, Node, Op, Plan, Program, Subgraph, Type, Value};
use std::collections::{BTreeMap, BTreeSet};

const MAX_DEPTH: usize = 32;

// Capture the exact graph, input order and resolved types before propagating
// the normal validation error. Ordinary validation never constructs a report.
type FailureHook<'a> = dyn FnMut(Option<&GraphRef>, &Node, &[Type], &Diagnostic) + 'a;

/// Engine-only metadata is separate from the public schedule literals.
#[derive(Debug, PartialEq, Eq)]
pub struct TypedPlan {
    pub schedule: Plan,
    pub collect_types: BTreeMap<usize, Type>,
    /// The declared main output of a subgraph. The root has no single output.
    pub result: Option<Type>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TypedProgram {
    pub main: TypedPlan,
    pub bodies: BTreeMap<GraphRef, TypedPlan>,
}

impl From<TypedProgram> for Program {
    fn from(typed: TypedProgram) -> Self {
        Self {
            main: typed.main.schedule,
            bodies: typed
                .bodies
                .into_iter()
                .map(|(key, body)| (key, body.schedule))
                .collect(),
        }
    }
}

struct Signature {
    params: Vec<Type>,
    required: BTreeMap<usize, String>,
    result: Type,
    exports: BTreeMap<String, Type>,
    has_stop: bool,
    depth: usize,
}

#[derive(Default)]
struct Planner<'a> {
    definitions: BTreeMap<GraphRef, &'a Subgraph>,
    active: BTreeSet<GraphRef>,
    signatures: BTreeMap<GraphRef, Signature>,
    plans: BTreeMap<GraphRef, TypedPlan>,
}

impl Planner<'_> {
    // Resolve dependencies before their callers so output types are available
    // even for a chain of calls whose value types change at every step.
    fn prepare(
        &mut self,
        key: &GraphRef,
        caller: &str,
        hook: &mut FailureHook<'_>,
    ) -> Result<usize, Diagnostic> {
        if let Some(sig) = self.signatures.get(key) {
            // A cached callee may have been reached on a much shorter path.
            if self.active.len() + sig.depth > MAX_DEPTH {
                return Err(Diagnostic::new("DEPTH", caller));
            }
            return Ok(sig.depth);
        }
        let &body = self
            .definitions
            .get(key)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", caller))?;
        if !self.active.insert(key.clone()) {
            return Err(Diagnostic::new("RECURSION", caller));
        }
        if self.active.len() > MAX_DEPTH {
            return Err(Diagnostic::new("DEPTH", caller));
        }

        let mut depth = 1;
        let mut params = BTreeMap::new();
        let mut required = BTreeMap::new();
        for node in &body.graph.nodes {
            let mut visit = |target: &GraphRef| -> Result<(), Diagnostic> {
                depth = depth.max(1 + self.prepare(target, &node.id, hook)?);
                Ok(())
            };
            match &node.op {
                Op::Call(target)
                | Op::ForLoop { body: target, .. }
                | Op::WhileLoop { body: target, .. } => visit(target)?,
                Op::Branch {
                    when_true,
                    when_false,
                } => {
                    visit(when_true)?;
                    visit(when_false)?;
                }
                Op::TextBranch { arms, default } => {
                    visit(default)?;
                    for target in arms.values() {
                        visit(target)?;
                    }
                }
                Op::Sequence { steps, cleanup } => {
                    for target in steps.iter().chain(cleanup) {
                        visit(target)?;
                    }
                }
                Op::Param { index, .. }
                    if !node.inputs.is_empty() || params.contains_key(index) =>
                {
                    return Err(Diagnostic::new("PARAM", &node.id));
                }
                Op::Param { index, ty, default } => {
                    if default.is_none() {
                        required.insert(*index, node.id.clone());
                    }
                    params.insert(*index, *ty);
                }
                _ => {}
            }
        }
        if !params.keys().copied().eq(0..params.len()) {
            return Err(Diagnostic::new("PARAM", &body.id));
        }
        let (mut plan, outputs) = plan_graph_at(&body.graph, &self.signatures, Some(key), hook)?;
        let result = *outputs
            .get(body.output.as_str())
            .ok_or_else(|| Diagnostic::new("OUTPUT", &body.id))?;
        if let Some(stop) = &body.stop {
            if outputs.get(stop.as_str()) != Some(&Type::Bool) {
                return Err(Diagnostic::new("STOP", &body.id));
            }
        }
        let mut exports = BTreeMap::new();
        for id in &body.exports {
            let ty = outputs
                .get(id.as_str())
                .ok_or_else(|| Diagnostic::new("OUTPUT", &body.id))?;
            if *id == body.output || exports.insert(id.clone(), *ty).is_some() {
                return Err(Diagnostic::new("OUTPUT", &body.id));
            }
        }
        self.active.remove(key);
        self.signatures.insert(
            key.clone(),
            Signature {
                params: params.into_values().collect(),
                required,
                result,
                exports,
                has_stop: body.stop.is_some(),
                depth,
            },
        );
        plan.result = Some(result);
        self.plans.insert(key.clone(), plan);
        Ok(depth)
    }
}

/// Validate all definitions, including unused ones. The root is outside the
/// limit of 32 nested subgraph invocations.
pub fn plan_all(graph: &Graph, subgraphs: &[Subgraph]) -> Result<Program, Diagnostic> {
    plan_all_typed(graph, subgraphs).map(Program::from)
}

/// Build the execution schedule and collection metadata in one validation pass.
pub fn plan_all_typed(graph: &Graph, subgraphs: &[Subgraph]) -> Result<TypedProgram, Diagnostic> {
    let planner = prepare_library(subgraphs)?;
    let (main, _) = plan_graph(graph, &planner.signatures)?;
    Ok(TypedProgram {
        main,
        bodies: planner.plans,
    })
}

/// Check positional arguments as for a wired call, without copying payloads
/// into synthetic constants. The main plan is empty for a host invocation.
pub fn plan_invocation(
    defs: &[Subgraph],
    key: &GraphRef,
    inputs: &[Type],
    site: &str,
) -> Result<TypedProgram, Diagnostic> {
    let planner = prepare_library(defs)?;
    let signature = planner
        .signatures
        .get(key)
        .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", site))?;
    if inputs.len() > signature.params.len() {
        return Err(Diagnostic::new("ARITY", site));
    }
    let call = Node {
        id: site.to_owned(),
        label: String::new(),
        op: Op::Call(key.clone()),
        inputs: vec!["arg".into(); inputs.len()],
        after: Vec::new(),
    };
    check_required_inputs(&call, &planner.signatures)?;
    output_type(None, &call, inputs, &planner.signatures)?;
    let (main, _) = plan_graph(&Graph { nodes: Vec::new() }, &planner.signatures)?;
    Ok(TypedProgram {
        main,
        bodies: planner.plans,
    })
}
fn prepare_library(subgraphs: &[Subgraph]) -> Result<Planner<'_>, Diagnostic> {
    prepare_library_with(subgraphs, &mut |_, _, _, _| {})
}
fn prepare_library_with<'a>(
    subgraphs: &'a [Subgraph],
    hook: &mut FailureHook<'_>,
) -> Result<Planner<'a>, Diagnostic> {
    let mut planner = Planner::default();
    for body in subgraphs {
        if body.id.trim().is_empty() {
            return Err(Diagnostic::new("EMPTY_ID", &body.id));
        }
        let key = GraphRef {
            id: body.id.clone(),
            version: body.version,
        };
        if planner.definitions.insert(key, body).is_some() {
            return Err(Diagnostic::new("DUPLICATE_GRAPH", &body.id));
        }
    }
    let keys: Vec<_> = planner.definitions.keys().cloned().collect();
    for key in keys {
        planner.prepare(&key, &key.id, hook)?;
    }
    Ok(planner)
}

/// Public outputs for every version after a single library validation.
pub fn library_types(
    defs: &[Subgraph],
) -> Result<BTreeMap<GraphRef, BTreeMap<String, Type>>, Diagnostic> {
    let planner = prepare_library(defs)?;
    Ok(planner
        .signatures
        .into_iter()
        .map(|(key, sig)| {
            let mut outputs = sig.exports;
            outputs.insert(planner.definitions[&key].output.clone(), sig.result);
            (key, outputs)
        })
        .collect())
}

/// Public output types in the same validated library used by the scheduler.
/// Only the primary output and declared exports are visible to callers.
pub fn public_types(
    defs: &[Subgraph],
    entry: &GraphRef,
) -> Result<BTreeMap<String, Type>, Diagnostic> {
    let planner = prepare_library(defs)?;
    let signature = planner
        .signatures
        .get(entry)
        .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &entry.id))?;
    let mut result = signature.exports.clone();
    result.insert(planner.definitions[entry].output.clone(), signature.result);
    Ok(result)
}

// Keep input positions in the original order, including the optional pad
// at input 0. Axis lengths are only known when the tensors are evaluated.
fn stack_type(node: &Node, inputs: &[Type]) -> Result<Type, Diagnostic> {
    let padded = matches!(node.op, Op::TensorStackPadded);
    let first = usize::from(padded);
    let Some(&expected) = inputs.get(first) else {
        return Err(Diagnostic::new("ARITY", &node.id));
    };
    let issue = |code, index: usize| Diagnostic::new(code, &format!("{} input={index}", node.id));
    if padded {
        let pad = inputs[0].numeric().map_err(|code| issue(code, 0))?;
        if !matches!(expected, Type::Tensor { dtype, .. } if dtype == pad) {
            return Err(issue("TYPE", first));
        }
    }
    let (dtype, rank) = match expected {
        Type::Tensor { dtype, rank } => (
            dtype,
            rank.checked_add(1).ok_or_else(|| issue("SHAPE", first))?,
        ),
        scalar => (scalar.numeric().map_err(|code| issue(code, first))?, 1),
    };
    for (index, &ty) in inputs.iter().enumerate().skip(first + 1) {
        if ty != expected {
            return Err(issue("TYPE", index));
        }
    }
    Ok(Type::Tensor { dtype, rank })
}

fn output_type(
    producer: Option<&Op>,
    node: &Node,
    inputs: &[Type],
    signatures: &BTreeMap<GraphRef, Signature>,
) -> Result<Type, Diagnostic> {
    use Type::{Bool, Number, Text};
    // Existing UTF-8 operations keep their vector interface. Raw Bytes
    // converts only to and from a one-dimensional u8 tensor.
    const BYTE_VECTOR: Type = Type::Vector(crate::Kind::U8);
    const BYTE_TENSOR: Type = Type::Tensor {
        dtype: crate::Kind::U8,
        rank: 1,
    };
    const COUNT: Type = Type::Scalar(crate::Kind::U64);

    let error = |code| Diagnostic::new(code, &node.id);
    let check_value = |value: &Value| {
        if matches!(value, Value::Enum(_)) {
            return Err(error("ENUM_TYPE"));
        }
        if matches!(
            value,
            Value::Tensor(_)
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
        ) {
            return Err(error("TYPE"));
        }
        value.check_typed().map_err(|code| {
            // Only rescan invalid vectors. Normal reads still parse each value once.
            if let ("NON_FINITE", Value::Vector(v)) = (code, value) {
                if let Some(i) = v.values.iter().position(|s| v.dtype.parse(s).is_err()) {
                    return Diagnostic::new(code, &format!("{} index={i}", node.id));
                }
            }
            error(code)
        })?;
        if matches!(value, Value::Number(n) if !n.is_finite())
            || matches!(value, Value::Array(values) if values.iter().any(|n| !n.is_finite()))
        {
            Err(error("NON_FINITE"))
        } else {
            Ok(value.ty())
        }
    };
    let resolve = |key: &GraphRef| signatures.get(key).ok_or_else(|| error("UNKNOWN_GRAPH"));
    let check = |inputs: &[Type], expected: &[Type], output| {
        if inputs.len() != expected.len() {
            Err(error("ARITY"))
        } else if inputs != expected {
            Err(error("TYPE"))
        } else {
            Ok(output)
        }
    };

    // Branches share a complete argument list and expose only the main output.
    let branch_result = |selector: Type, target: &GraphRef| {
        let callee = resolve(target)?;
        let Some((actual, args)) = inputs.split_first() else {
            return Err(error("ARITY"));
        };
        if *actual != selector {
            return Err(error("TYPE"));
        }
        check(args, &callee.params, callee.result)
    };
    let signature = |expected: &[Type], output| check(inputs, expected, output);
    let check_index = |axis: usize, text: &str| {
        crate::tensor_index(text)
            .map_err(|code| Diagnostic::new(code, &format!("{} axis={axis}", node.id)))
    };
    let check_count = |axis: usize, text: &str| {
        crate::tensor_length(text)
            .map_err(|code| Diagnostic::new(code, &format!("{} axis={axis}", node.id)))
    };
    match &node.op {
        Op::Param { ty: Type::Enum, .. } => Err(error("ENUM_TYPE")),
        Op::Param {
            ty:
                Type::IndexOption
                | Type::Fixed { .. }
                | Type::BitSet { .. }
                | Type::Path
                | Type::Timestamp
                | Type::Bytes
                | Type::Set(_)
                | Type::BoolSet
                | Type::Complex(_)
                | Type::RngState
                | Type::BoolTensor { .. },
            ..
        } => Err(error("TYPE")),
        Op::Param {
            ty: Type::Tensor { rank: 0, .. },
            ..
        } => Err(error("SHAPE")),
        Op::Param { ty, default, .. } => {
            if let Some(value) = default {
                if check_value(value)? != *ty {
                    return Err(error("TYPE"));
                }
            }
            signature(&[], *ty)
        }
        Op::Array if inputs.iter().all(|ty| *ty == Number) => Ok(Type::Array),
        Op::Array => Err(error("TYPE")),
        Op::ArrayTripCount { .. } => {
            if inputs.len() < 2 {
                Err(error("ARITY"))
            } else if inputs.iter().all(|ty| *ty == Type::Array) {
                Ok(Number)
            } else {
                Err(error("TYPE"))
            }
        }
        Op::Periodic(config) => {
            if !config.valid() {
                return Err(error("TIME_CONFIG"));
            }
            signature(&[Type::Array], Type::Array)
        }
        Op::TimingTap { .. } => {
            signature(&[Type::Array], Type::Array)?;
            if !matches!(producer, Some(Op::Periodic(_))) {
                return Err(error("TIME_SOURCE"));
            }
            Ok(Type::Array)
        }
        Op::Pipeline(config) => {
            if !config.valid() {
                return Err(error("SYNC_CONFIG"));
            }
            signature(&[Type::Array], Type::Array)
        }
        Op::StreamTap { .. } => {
            signature(&[Type::Array], Type::Array)?;
            if !matches!(producer, Some(Op::Pipeline(_))) {
                return Err(error("SYNC_SOURCE"));
            }
            Ok(Type::Array)
        }
        Op::Cast { dtype, .. } => match inputs {
            [ty] => {
                ty.numeric().map_err(error)?;
                Ok(dtype.scalar())
            }
            _ => Err(error("ARITY")),
        },
        Op::RngState {
            method,
            version,
            state,
        } => {
            crate::check_rng_state(method, *version, state).map_err(error)?;
            signature(&[], Type::RngState)
        }
        Op::RandomUniform => match inputs {
            [Type::Scalar(crate::Kind::U64) | Type::RngState] => Ok(Number),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::FixedPoint { fraction_bits } => match inputs {
            [ty] => {
                let dtype = ty.numeric().map_err(error)?;
                dtype.check_fixed_bits(*fraction_bits).map_err(error)?;
                Ok(Type::Fixed {
                    dtype,
                    fraction_bits: *fraction_bits,
                })
            }
            _ => Err(error("ARITY")),
        },
        Op::BitSet { width } => {
            crate::check_bit_width(*width).map_err(error)?;
            signature(
                &[Type::Tensor {
                    dtype: crate::Kind::U32,
                    rank: 1,
                }],
                Type::BitSet { width: *width },
            )
        }
        Op::Path { .. } => signature(&[Text], Type::Path),
        Op::Timestamp { .. } => signature(
            &[
                Type::Scalar(crate::Kind::I64),
                Type::Scalar(crate::Kind::U32),
            ],
            Type::Timestamp,
        ),
        Op::SplitTimestamp { .. } => signature(&[Type::Timestamp], Type::Scalar(crate::Kind::I64)),
        Op::MakeComplex => match inputs {
            [real, imaginary] => {
                let a = real.numeric().map_err(error)?;
                let b = imaginary.numeric().map_err(error)?;
                if a.is_integer() || b.is_integer() {
                    return Err(error("TYPE"));
                }
                Ok(Type::Complex(a.common(b, false).map_err(error)?))
            }
            _ => Err(error("ARITY")),
        },
        Op::SplitComplex => match inputs {
            [Type::Complex(dtype)] if !dtype.is_integer() => Ok(dtype.scalar()),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::BoolTensor { shape, values } => {
            crate::check_bool_tensor(shape, values).map_err(error)?;
            signature(&[], Type::BoolTensor { rank: shape.len() })
        }
        Op::MakeSet => match inputs {
            [Type::Tensor { dtype, rank: 1 }] if dtype.is_integer() => Ok(Type::Set(*dtype)),
            [Type::BoolTensor { rank: 1 }] => Ok(Type::BoolSet),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::SetCount => match inputs {
            [Type::Set(_) | Type::BoolSet] => Ok(COUNT),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::SetContains => match inputs {
            [Type::Set(dtype), Type::Scalar(query)] if dtype == query => Ok(Bool),
            [Type::BoolSet, Bool] => Ok(Bool),
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::BoolAll => match inputs {
            [Type::BoolTensor { .. }] => Ok(Bool),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorStack | Op::TensorStackPadded => stack_type(node, inputs),
        Op::TensorMask => match inputs {
            [
                tensor @ Type::Tensor { rank: 1, .. },
                Type::BoolTensor { rank: 1 },
            ] => Ok(*tensor),
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorFill { shape } => match inputs {
            [value] => {
                let dtype = value.numeric().map_err(error)?;
                crate::tensor_size(shape).map_err(error)?;
                Ok(Type::Tensor {
                    dtype,
                    rank: shape.len(),
                })
            }
            _ => Err(error("ARITY")),
        },
        Op::TensorReplace { indices } => match inputs {
            [tensor @ Type::Tensor { dtype, rank }, replacement] => {
                if indices.len() != *rank {
                    return Err(error("SHAPE"));
                }
                if *replacement != dtype.scalar() {
                    return Err(error("TYPE"));
                }
                for (axis, text) in indices.iter().enumerate() {
                    check_index(axis, text)?;
                }
                Ok(*tensor)
            }
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorReverse { axis } => match inputs {
            [tensor @ Type::Tensor { .. }] => {
                crate::tensor_index(axis).map_err(error)?;
                Ok(*tensor)
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorSlice { starts, counts } => match inputs {
            [tensor @ Type::Tensor { rank, .. }] => {
                if starts.len() != *rank || counts.len() != *rank {
                    return Err(error("SHAPE"));
                }
                for (axis, (start, count)) in starts.iter().zip(counts).enumerate() {
                    check_index(axis, start)?;
                    if let Some(text) = count {
                        check_count(axis, text)?;
                    }
                }
                Ok(*tensor)
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorInsert { position } => match inputs {
            [tensor @ Type::Tensor { rank: 1, .. }, inserted] if tensor == inserted => {
                check_index(0, position)?;
                Ok(*tensor)
            }
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorConcat { axis } => match inputs {
            [tensor @ Type::Tensor { .. }, other] if tensor == other => {
                crate::tensor_index(axis).map_err(error)?;
                Ok(*tensor)
            }
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorSort { .. } | Op::TensorRotate { .. } | Op::TensorUnique => match inputs {
            [tensor @ Type::Tensor { rank: 1, .. }] => {
                if let Op::TensorRotate { shift } = &node.op {
                    crate::tensor_index(shift).map_err(error)?;
                }
                Ok(*tensor)
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorDelete { start, count } => match inputs {
            [tensor @ Type::Tensor { rank: 1, .. }] => {
                check_index(0, start)?;
                check_count(0, count)?;
                Ok(*tensor)
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorSplit {
            direction,
            position,
        } => match inputs {
            [tensor @ Type::Tensor { rank: 2, .. }] => {
                check_index(direction.axis(), position)?;
                Ok(*tensor)
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorStride => match inputs {
            [
                tensor @ Type::Tensor { rank: 1, .. },
                Type::Scalar(crate::Kind::I64),
                COUNT,
            ] => Ok(*tensor),
            [_, _, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorChannels { count } => match inputs {
            [tensor @ Type::Tensor { rank: 1, .. }] => {
                crate::channel_count(count).map_err(error)?;
                Ok(*tensor)
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorFind => match inputs {
            [
                Type::Tensor { dtype, rank: 1 },
                needle,
                Type::Scalar(crate::Kind::I64),
            ] if *needle == dtype.scalar() => Ok(Type::IndexOption),
            [_, _, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorExtrema => match inputs {
            [Type::Tensor { dtype, rank: 1 }] => Ok(dtype.scalar()),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::TensorShape | Op::TensorCount | Op::Transpose => match inputs {
            [tensor @ Type::Tensor { rank, .. }] => match node.op {
                Op::TensorShape => Ok(Type::Vector(crate::Kind::U64)),
                Op::TensorCount => Ok(COUNT),
                _ if *rank == 2 => Ok(*tensor),
                _ => Err(error("TYPE")),
            },
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::Reshape { shape } => match inputs {
            [Type::Vector(dtype) | Type::Tensor { dtype, .. }] => {
                let size = crate::tensor_size(shape).map_err(error)?;
                if matches!(producer, Some(Op::Constant(Value::Vector(v))) if v.values.len() as u64 != size)
                {
                    return Err(error("SHAPE"));
                }
                Ok(Type::Tensor {
                    dtype: *dtype,
                    rank: shape.len(),
                })
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::NdIndex { indices } => match inputs {
            [Type::Tensor { dtype, rank }] => {
                if indices.len() != *rank {
                    return Err(error("SHAPE"));
                }
                for (axis, index) in indices.iter().enumerate() {
                    if let Some(text) = index {
                        check_index(axis, text)?;
                    }
                }
                let remaining = indices.iter().filter(|i| i.is_none()).count();
                Ok(if remaining == 0 {
                    dtype.scalar()
                } else {
                    Type::Tensor {
                        dtype: *dtype,
                        rank: remaining,
                    }
                })
            }
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::Size if matches!(inputs, [Type::Vector(_)]) => Ok(Number),
        Op::Sum | Op::Size => match inputs {
            [Type::Vector(k)] => Ok(k.scalar()),
            _ => signature(&[Type::Array], Number),
        },
        Op::Index => match inputs {
            [Type::Vector(k), Number] => Ok(k.scalar()),
            _ => signature(&[Type::Array, Number], Number),
        },
        Op::Append if matches!(inputs,[Type::Vector(k),t] if *t==k.scalar()) => Ok(inputs[0]),
        Op::Append => signature(&[Type::Array, Number], Type::Array),
        Op::Port { id } => {
            let [source] = inputs else {
                return Err(error("ARITY"));
            };
            match (producer, source) {
                (Some(Op::Call(target)), _) => resolve(target)?
                    .exports
                    .get(id)
                    .copied()
                    .ok_or_else(|| error("OUTPUT")),
                (Some(Op::TensorStackPadded), Type::Tensor { rank, .. })
                    if id == crate::VALID_PORT =>
                {
                    Ok(Type::BoolTensor { rank: *rank })
                }
                (Some(Op::TensorMask), _) if id == crate::INDICES_PORT => Ok(Type::Tensor {
                    dtype: crate::Kind::U64,
                    rank: 1,
                }),
                (Some(Op::DivRem { .. }), _) if id == crate::REMAINDER_PORT => Ok(*source),
                (Some(Op::RandomUniform), Number) if id == crate::STATE_PORT => Ok(Type::RngState),
                (Some(Op::SplitTimestamp { .. }), _) if id == crate::NANOS_PORT => {
                    Ok(Type::Scalar(crate::Kind::U32))
                }
                (Some(Op::SplitComplex), _) if id == crate::IMAGINARY_PORT => Ok(*source),
                (Some(Op::TextReplace), Text) if id == crate::COUNT_PORT => Ok(COUNT),
                (Some(Op::TensorChannels { count }), _) => {
                    // Channel zero is the primary output. The remaining ports
                    // use the exact positive decimal suffix, with no aliases.
                    let channels = crate::channel_count(count).map_err(error)?;
                    let index = id
                        .strip_prefix("ch")
                        .and_then(|n| crate::channel_count(n).ok());
                    if index.is_some_and(|i| i < channels) {
                        Ok(*source)
                    } else {
                        Err(error("OUTPUT"))
                    }
                }
                (Some(Op::TensorExtrema), _) => match id.as_str() {
                    crate::MIN_PORT => Ok(*source),
                    crate::MAX_INDEX_PORT | crate::MIN_INDEX_PORT => Ok(COUNT),
                    _ => Err(error("OUTPUT")),
                },
                (
                    Some(Op::TensorDelete { .. } | Op::TensorSplit { .. }),
                    Type::Tensor { dtype, .. },
                ) if id == crate::REMOVED_PORT => Ok(Type::Tensor {
                    dtype: *dtype,
                    rank: 1,
                }),
                _ => Err(error("OUTPUT")),
            }
        }
        Op::Branch {
            when_true,
            when_false,
        } => {
            let output = branch_result(Bool, when_true)?;
            if branch_result(Bool, when_false)? != output {
                return Err(error("TYPE"));
            }
            Ok(output)
        }
        Op::TextBranch { arms, default } => {
            let output = branch_result(Text, default)?;
            for target in arms.values() {
                if branch_result(Text, target)? != output {
                    return Err(error("TYPE"));
                }
            }
            Ok(output)
        }
        Op::Call(target) => {
            let callee = resolve(target)?;
            if inputs.len() > callee.params.len() {
                return Err(error("ARITY"));
            }
            signature(&callee.params[..inputs.len()], callee.result)
        }
        Op::Sequence { steps, cleanup } => {
            let [original] = inputs else {
                return Err(error("ARITY"));
            };
            if steps.is_empty() {
                return Err(error("ARITY"));
            }
            let mut current = *original;
            for target in steps {
                let step = resolve(target)?;
                current = check(&[current], &step.params, step.result)?;
            }
            if let Some(target) = cleanup {
                let step = resolve(target)?;
                check(&[*original], &step.params, step.result)?;
            }
            Ok(current)
        }
        Op::ForLoop { body, .. } | Op::WhileLoop { body, .. } => {
            let callee = resolve(body)?;
            let args = if let Op::WhileLoop { max_iterations, .. } = &node.op {
                if !(1..=100_000).contains(max_iterations) {
                    return Err(error("COUNT"));
                }
                if !callee.has_stop {
                    return Err(error("STOP"));
                }
                inputs
            } else {
                if matches!(
                    node.op,
                    Op::ForLoop {
                        early_exit: true,
                        ..
                    }
                ) && !callee.has_stop
                {
                    return Err(error("STOP"));
                }
                let [count, rest @ ..] = inputs else {
                    return Err(error("ARITY"));
                };
                if *count != Number {
                    return Err(error("TYPE"));
                }
                rest
            };
            let [state, extra @ ..] = args else {
                return Err(error("ARITY"));
            };
            let [initial, index, params @ ..] = &callee.params[..] else {
                return Err(error("ARITY"));
            };
            if state != initial || *index != Number || *state != callee.result {
                return Err(error("TYPE"));
            }
            check(extra, params, *state)
        }
        Op::Collect { value, accept } => {
            if inputs.len() != 1 {
                return Err(error("ARITY"));
            }
            let Some(Op::ForLoop { body, .. }) = producer else {
                return Err(error("COLLECT"));
            };
            let callee = resolve(body)?;
            let exported = |id: &str| {
                callee
                    .exports
                    .get(id)
                    .copied()
                    .ok_or_else(|| error("COLLECT"))
            };
            let sample = value
                .as_deref()
                .map(exported)
                .transpose()?
                .unwrap_or(callee.result);
            if exported(accept)? != Bool {
                return Err(error("TYPE"));
            }
            match sample {
                Bool => Ok(Type::BoolTensor { rank: 1 }),
                Number | Type::Scalar(crate::Kind::F64) => Ok(Type::Array),
                Type::Scalar(dtype) => Ok(Type::Vector(dtype)),
                _ => Err(error("TYPE")),
            }
        }
        Op::Iterations => match inputs {
            [_] if matches!(producer, Some(Op::ForLoop { .. })) => Ok(Number),
            [_] => Err(error("ITERATIONS")),
            _ => Err(error("ARITY")),
        },
        Op::History => match inputs {
            [Number] => Ok(Type::Array),
            [_] => Err(error("HISTORY")),
            _ => Err(error("ARITY")),
        },
        Op::Acquire { .. } => signature(&[], Type::Array),
        Op::Constant(value) => signature(&[], check_value(value)?),
        Op::InRange { .. } | Op::Clamp => {
            let [value, lower, upper] = inputs else {
                return Err(error("ARITY"));
            };
            let common = value
                .numeric()
                .map_err(error)?
                .common_three(
                    lower.numeric().map_err(error)?,
                    upper.numeric().map_err(error)?,
                )
                .map_err(error)?;
            Ok(if matches!(node.op, Op::Clamp) {
                common.scalar()
            } else {
                Bool
            })
        }
        Op::BoolAnd | Op::BoolOr | Op::BoolXor => signature(&[Bool, Bool], Bool),
        Op::BoolNot => signature(&[Bool], Bool),
        // Keep the original width and signedness. No numeric promotion.
        Op::BitAnd | Op::BitXor => match inputs {
            [Type::Scalar(kind), other] if kind.is_integer() && kind.scalar() == *other => {
                Ok(*other)
            }
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::BitNot => match inputs {
            [Type::Scalar(kind)] if kind.is_integer() => Ok(kind.scalar()),
            [_] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::BitShift { .. } | Op::BitRotate { .. } | Op::BitExtract => {
            let arity = if matches!(node.op, Op::BitExtract) {
                3
            } else {
                2
            };
            if inputs.len() != arity {
                return Err(error("ARITY"));
            }
            match inputs {
                [Type::Scalar(kind), controls @ ..]
                    if kind.unsigned_width().is_some()
                        && controls.iter().all(|ty| *ty == COUNT) =>
                {
                    Ok(kind.scalar())
                }
                _ => Err(error("TYPE")),
            }
        }
        Op::Select => match inputs {
            // Enum is a runtime marker without the definition identity needed
            // to prove that both choices have the same type.
            [Bool, a, b] if a == b && *a != Type::Enum => Ok(*a),
            [Bool, a, b] => Ok(a
                .numeric()
                .map_err(error)?
                .common(b.numeric().map_err(error)?, false)
                .map_err(error)?
                .scalar()),
            [_, _, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::DivRem { .. } => match inputs {
            [Type::Scalar(a), Type::Scalar(b)] if a.is_integer() && b.is_integer() => {
                let common = a.common(*b, false).map_err(error)?;
                if !common.is_integer() {
                    return Err(error("PROMOTION"));
                }
                Ok(common.scalar())
            }
            [_, _] => Err(error("TYPE")),
            _ => Err(error("ARITY")),
        },
        Op::Negate | Op::Absolute => match inputs {
            [ty] => {
                let kind = ty.numeric().map_err(error)?;
                if matches!(node.op, Op::Negate) && kind.unsigned_width().is_some() {
                    return Err(error("TYPE"));
                }
                Ok(*ty)
            }
            _ => Err(error("ARITY")),
        },
        Op::Power => signature(&[Number, Number], Number),
        Op::Log if inputs.len() == 2 => signature(&[Number, Number], Number),
        Op::Reciprocal
        | Op::Sqrt
        | Op::Log
        | Op::Exp
        | Op::Sin
        | Op::Cos
        | Op::Tan
        | Op::InverseTrig { .. }
        | Op::RoundEven
        | Op::Ceil
        | Op::Floor => signature(&[Number], Number),
        Op::Equal | Op::NotEqual
            if matches!(
                inputs,
                [Bool, Bool] | [Text, Text] | [Type::IndexOption, Type::IndexOption]
            ) =>
        {
            Ok(Bool)
        }
        Op::Add
        | Op::Subtract
        | Op::Multiply
        | Op::Divide
        | Op::Equal
        | Op::NotEqual
        | Op::Greater
        | Op::Less
        | Op::GreaterEqual
        | Op::LessEqual => {
            let [a, b] = inputs else {
                return Err(error("ARITY"));
            };
            let ty = a
                .numeric()
                .map_err(error)?
                .common(b.numeric().map_err(error)?, matches!(node.op, Op::Divide))
                .map_err(error)?;
            Ok(match node.op {
                Op::Add | Op::Subtract | Op::Multiply | Op::Divide => ty.scalar(),
                _ => Bool,
            })
        }
        Op::Concat => signature(&[Text, Text], Text),
        Op::Length | Op::ByteLength => signature(&[Text], Number),
        Op::ToBytes => signature(&[BYTE_TENSOR], Type::Bytes),
        Op::FromBytes => signature(&[Type::Bytes], BYTE_TENSOR),
        Op::Utf8Encode => signature(&[Text], BYTE_VECTOR),
        Op::Utf8Decode => signature(&[BYTE_VECTOR], Text),
        Op::TextSlice => signature(&[Text, COUNT, COUNT], Text),
        Op::TextFind => signature(&[Text, Text, COUNT], Type::IndexOption),
        Op::TextReplace => signature(&[Text, Text, Text], Text),
        Op::TextCase { .. } | Op::TextTrim { .. } => signature(&[Text], Text),
        Op::ByteSlice => signature(&[BYTE_VECTOR, COUNT, COUNT], BYTE_VECTOR),
        Op::ScalarCount | Op::Utf8Size => signature(&[Text], COUNT),
        Op::EnumSelect {
            definition,
            selected,
        } => {
            definition.lookup(*selected).map_err(|e| error(e.code))?;
            signature(&[], Type::Enum)
        }
        Op::EnumCase {
            type_id,
            arms,
            default,
        } => {
            signature(&[Type::Enum], Type::Enum)?;
            let Some(Op::EnumSelect {
                definition,
                selected,
            }) = producer
            else {
                return Err(error("ENUM_TYPE"));
            };
            if definition.type_id != *type_id {
                return Err(error("ENUM_TYPE"));
            }
            let selection = definition.select(*selected)?;
            let result = definition
                .dispatch(&selection, arms, default.as_ref())
                .map_err(|e| Diagnostic::new(e.code, &format!("{} ({})", node.id, e.node)))?;
            let ty = check_value(result)?;
            for value in arms.values().chain(default.iter()) {
                if check_value(value)? != ty {
                    return Err(error("TYPE"));
                }
            }
            Ok(ty)
        }
        Op::Case { arms, default } => {
            let output = signature(&[Text], check_value(default)?)?;
            for value in arms.values() {
                if check_value(value)? != output {
                    return Err(error("TYPE"));
                }
            }
            Ok(output)
        }
        Op::Display => match inputs {
            [ty] => Ok(*ty),
            _ => Err(error("ARITY")),
        },
    }
}

/// Check the graph and group its node indices into dependency levels.
/// Within each level only the stable ID determines the order.
pub fn validate(graph: &Graph) -> Result<Plan, Diagnostic> {
    Ok(plan_all(graph, &[])?.main)
}

// SUB-003. The editor retains empty slots when a wire is removed. Report
// these together with omitted trailing inputs, in port order, before resolving
// source IDs or scheduling any part of the graph.
fn check_required_inputs(
    node: &Node,
    signatures: &BTreeMap<GraphRef, Signature>,
) -> Result<(), Diagnostic> {
    let Op::Call(target) = &node.op else {
        return Ok(());
    };
    let Some(callee) = signatures.get(target) else {
        // Preserve the existing UNKNOWN_GRAPH diagnostic during type checking.
        return Ok(());
    };
    let mut missing = Vec::new();
    for (&index, id) in &callee.required {
        if node.inputs.get(index).is_none_or(String::is_empty) {
            missing.push(id);
        }
    }
    if !missing.is_empty() {
        let ports = serde_json::to_string(&missing).expect("string IDs are JSON serializable");
        let context = format!("{} missing={ports}", node.id);
        return Err(Diagnostic::new("ARITY", &context));
    }
    Ok(())
}

fn plan_graph<'a>(
    graph: &'a Graph,
    signatures: &BTreeMap<GraphRef, Signature>,
) -> Result<(TypedPlan, BTreeMap<&'a str, Type>), Diagnostic> {
    plan_graph_at(graph, signatures, None, &mut |_, _, _, _| {})
}

fn plan_graph_at<'a>(
    graph: &'a Graph,
    signatures: &BTreeMap<GraphRef, Signature>,
    scope: Option<&GraphRef>,
    hook: &mut FailureHook<'_>,
) -> Result<(TypedPlan, BTreeMap<&'a str, Type>), Diagnostic> {
    let main = scope.is_none();
    let nodes = &graph.nodes;
    let crate::cycle::Dependencies {
        ids,
        mut pending,
        consumers,
        mut ready,
    } = crate::cycle::dependencies(graph, |node| check_required_inputs(node, signatures))?;
    let mut outputs = BTreeMap::new();
    let mut levels = Vec::new();
    let mut collect_types = BTreeMap::new();
    while !ready.is_empty() {
        let mut next = Vec::new();
        for &i in &ready {
            let node = &nodes[i];
            let inputs: Vec<_> = node.inputs.iter().map(|id| outputs[id.as_str()]).collect();
            if matches!(node.op, Op::Acquire { .. }) && (!main || !node.after.is_empty()) {
                return Err(Diagnostic::new("DAQ", &node.id));
            }
            if main && matches!(node.op, Op::Param { .. }) {
                return Err(Diagnostic::new("PARAM", &node.id));
            }
            let producer = node.inputs.first().map(|id| &nodes[ids[id.as_str()]].op);
            let ty = output_type(producer, node, &inputs, signatures)
                .inspect_err(|error| hook(scope, node, &inputs, error))?;
            if matches!(node.op, Op::History) {
                let source = &nodes[ids[node.inputs[0].as_str()]];
                if !matches!(source.op, Op::ForLoop { .. }) {
                    return Err(Diagnostic::new("HISTORY", &node.id));
                }
            }
            if matches!(node.op, Op::Collect { .. }) {
                collect_types.insert(i, ty);
            }
            outputs.insert(node.id.as_str(), ty);
            for &consumer in &consumers[i] {
                pending[consumer] -= 1;
                if pending[consumer] == 0 {
                    next.push(consumer);
                }
            }
        }
        next.sort_unstable_by_key(|&i| &nodes[i].id);
        levels.push(ready);
        ready = next;
    }

    if let Some(edge) = crate::cycle::unresolved_cycle(nodes, &ids, &pending).first() {
        return Err(Diagnostic::new("CYCLE", &edge.source));
    }
    Ok((
        TypedPlan {
            schedule: Plan { levels },
            collect_types,
            result: None,
        },
        outputs,
    ))
}

/// A failed binary arithmetic check. Input indices are zero-based.
#[derive(Debug, serde::Serialize)]
pub struct WireIssue {
    pub graph: Option<GraphRef>,
    pub target: String,
    pub code: &'static str,
    pub inputs: Vec<WireInput>,
    pub invalid_indices: Vec<usize>,
}

#[derive(Debug, serde::Serialize)]
pub struct WireInput {
    pub source: String,
    pub index: usize,
    pub actual: Type,
}

/// Inspect only a confirmed error from the ordinary validator. The same
/// planner visits unused definitions, resolves versions and picks the first
/// failure. No node is executed and no diagnostic text is parsed.
pub fn arithmetic_wire_issue(project: &crate::Project, expected: &Diagnostic) -> Option<WireIssue> {
    if !matches!(expected.code, "TYPE" | "PROMOTION") {
        return None;
    }
    let mut issue = None;
    let mut capture =
        |graph: Option<&GraphRef>, node: &Node, types: &[Type], error: &Diagnostic| {
            if error != expected
                || types.len() != 2
                || !matches!(node.op, Op::Add | Op::Subtract | Op::Multiply | Op::Divide)
            {
                return;
            }
            let inputs: Vec<_> = node
                .inputs
                .iter()
                .zip(types)
                .enumerate()
                .map(|(index, (source, &actual))| WireInput {
                    source: source.clone(),
                    index,
                    actual,
                })
                .collect();
            // PROMOTION means no common lossless type exists for the pair.
            // TYPE identifies exactly those operands that are not numeric.
            let invalid_indices = inputs
                .iter()
                .filter(|input| error.code == "PROMOTION" || input.actual.numeric().is_err())
                .map(|input| input.index)
                .collect();
            issue = Some(WireIssue {
                graph: graph.cloned(),
                target: node.id.clone(),
                code: error.code,
                inputs,
                invalid_indices,
            });
        };
    if let Ok(planner) = prepare_library_with(&project.subgraphs, &mut capture) {
        let _ = plan_graph_at(&project.graph, &planner.signatures, None, &mut capture);
    }
    issue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_marks_only_the_non_numeric_operand() {
        let project = crate::Project {
            schema_version: 2,
            graph: Graph {
                nodes: vec![
                    number("left"),
                    node("right", Op::Constant(Value::Text("停止".into())), &[]),
                    node("quotient", Op::Divide, &["left", "right"]),
                ],
            },
            subgraphs: vec![],
            layout: BTreeMap::new(),
        };
        let error = validate(&project.graph).unwrap_err();
        let issue = arithmetic_wire_issue(&project, &error).unwrap();
        assert_eq!(issue.target, "quotient");
        assert_eq!(issue.code, "TYPE");
        assert_eq!(issue.invalid_indices, [1]);
        assert_eq!(issue.inputs[1].source, "right");
    }

    #[test]
    fn legacy_schedule_literals_remain_complete() {
        let expected = Program {
            main: Plan { levels: vec![] },
            bodies: BTreeMap::new(),
        };
        let empty = Graph { nodes: vec![] };
        assert_eq!(plan_all(&empty, &[]).unwrap(), expected);
        assert_eq!(validate(&empty).unwrap(), Plan { levels: vec![] });
    }

    fn node(id: &str, op: Op, inputs: &[&str]) -> Node {
        Node {
            id: id.into(),
            label: String::new(),
            op,
            inputs: inputs.iter().map(|s| s.to_string()).collect(),
            after: vec![],
        }
    }

    fn number(id: &str) -> Node {
        node(id, Op::Constant(Value::Number(1.0)), &[])
    }

    fn reject(nodes: Vec<Node>, code: &'static str, id: &str) {
        assert_eq!(
            validate(&Graph { nodes }).err(),
            Some(Diagnostic::new(code, id))
        );
    }

    #[test]
    fn empty_graph_and_invalid_ids() {
        assert!(
            validate(&Graph { nodes: vec![] })
                .unwrap()
                .levels
                .is_empty()
        );
        for id in ["", "  "] {
            reject(vec![number(id)], "EMPTY_ID", id);
        }
        reject(vec![number("a"), number("a")], "DUPLICATE_ID", "a");
        reject(
            vec![node("a", Op::Display, &["missing"])],
            "UNKNOWN_NODE",
            "a",
        );
        let mut n = number("a");
        n.after.push("missing".into());
        reject(vec![n], "UNKNOWN_NODE", "a");
    }

    #[test]
    fn levels_sort_by_id_and_count_repeated_edges() {
        let mut sum = node("c", Op::Add, &["b", "b"]);
        sum.after.push("b".into());
        let mut gate = number("e");
        gate.after.push("c".into());
        let mut graph = Graph {
            nodes: vec![
                sum,
                number("b"),
                gate,
                node("d", Op::Display, &["a"]),
                number("a"),
            ],
        };
        for _ in 0..2 {
            let levels = validate(&graph).unwrap().levels;
            let names: Vec<Vec<_>> = levels
                .iter()
                .map(|level| level.iter().map(|&i| graph.nodes[i].id.as_str()).collect())
                .collect();
            assert_eq!(names, [vec!["a", "b"], vec!["c", "d"], vec!["e"]]);
            graph.nodes.reverse();
        }
    }

    #[test]
    fn cycles_include_control_edges_and_exclude_blocked_consumers() {
        let mut b = number("b");
        b.after.push("c".into());
        reject(
            vec![
                node("a", Op::Display, &["b"]),
                b,
                node("c", Op::Display, &["b"]),
            ],
            "CYCLE",
            "b",
        );
        reject(vec![node("x", Op::Display, &["x"])], "CYCLE", "x");
    }

    #[test]
    fn signatures_and_type_propagation() {
        let text = node("s", Op::Constant(Value::Text("日".into())), &[]);
        for op in [Op::Add, Op::Multiply, Op::Divide, Op::Greater] {
            reject(
                vec![number("a"), node("x", op.clone(), &["a"])],
                "ARITY",
                "x",
            );
            reject(
                vec![number("a"), text.clone(), node("x", op, &["a", "s"])],
                "TYPE",
                "x",
            );
        }
        for op in [Op::ByteLength, Op::Length, Op::Display] {
            reject(vec![node("x", op, &[])], "ARITY", "x");
        }
        reject(
            vec![number("a"), node("x", Op::Concat, &["a", "a"])],
            "TYPE",
            "x",
        );
        reject(
            vec![
                number("a"),
                node("x", Op::Constant(Value::Bool(true)), &["a"]),
            ],
            "ARITY",
            "x",
        );
        let mut nodes = vec![
            text,
            node("d", Op::Display, &["s"]),
            node("t", Op::Concat, &["s", "d"]),
            node("n", Op::Length, &["t"]),
            node("m", Op::ByteLength, &["s"]),
            node("b", Op::Greater, &["m", "n"]),
            node("v", Op::Display, &["b"]),
        ];
        validate(&Graph {
            nodes: nodes.clone(),
        })
        .unwrap();
        nodes.push(node("x", Op::Multiply, &["v", "n"]));
        reject(nodes, "TYPE", "x");
    }

    #[test]
    fn case_checks_all_arms_even_if_not_selected() {
        let case = |arm, default| {
            node(
                "x",
                Op::Case {
                    arms: BTreeMap::from([("unused".into(), arm)]),
                    default,
                },
                &["s"],
            )
        };
        let s = node("s", Op::Constant(Value::Text(String::new())), &[]);
        let zero = Value::Number(0.0);
        reject(
            vec![s.clone(), case(Value::Bool(true), zero.clone())],
            "TYPE",
            "x",
        );
        reject(
            vec![number("s"), case(zero.clone(), zero.clone())],
            "TYPE",
            "x",
        );
        for n in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let value = Value::Number(n);
            reject(
                vec![node("x", Op::Constant(value.clone()), &[])],
                "NON_FINITE",
                "x",
            );
            reject(
                vec![s.clone(), case(value.clone(), zero.clone())],
                "NON_FINITE",
                "x",
            );
            reject(
                vec![s.clone(), case(zero.clone(), value)],
                "NON_FINITE",
                "x",
            );
        }
        validate(&Graph {
            nodes: vec![
                s,
                case(zero.clone(), zero),
                node("y", Op::Divide, &["x", "x"]),
            ],
        })
        .unwrap();
    }
    fn key(id: &str) -> GraphRef {
        GraphRef {
            id: id.into(),
            version: 1,
        }
    }

    fn body(id: &str, nodes: Vec<Node>) -> Subgraph {
        Subgraph {
            id: id.into(),
            version: 1,
            graph: Graph { nodes },
            output: "out".into(),
            exports: vec![],
            stop: None,
        }
    }

    fn param(id: &str, index: usize, ty: Type) -> Node {
        node(
            id,
            Op::Param {
                index,
                ty,
                default: None,
            },
            &[],
        )
    }

    fn rejects(nodes: Vec<Node>, subs: &[Subgraph], code: &str) {
        let error = plan_all(&Graph { nodes }, subs).expect_err("expected diagnostic");
        assert_eq!(error.code, code);
    }

    #[test]
    fn validates_array_operations_and_literals() {
        let nodes = vec![
            node("empty", Op::Array, &[]),
            node("n", Op::Size, &["empty"]),
            node("a", Op::Append, &["empty", "n"]),
            node("x", Op::Index, &["a", "n"]),
            node("sum", Op::Sum, &["a"]),
            node("diff", Op::Subtract, &["x", "sum"]),
            node("result", Op::Array, &["diff", "x"]),
        ];
        validate(&Graph { nodes }).unwrap();
        reject(
            vec![node(
                "bad",
                Op::Constant(Value::Array(vec![1.0, f64::NAN])),
                &[],
            )],
            "NON_FINITE",
            "bad",
        );
        reject(
            vec![node("a", Op::Array, &[]), node("b", Op::Array, &["a"])],
            "TYPE",
            "b",
        );
        reject(
            vec![number("n"), node("a", Op::History, &["n"])],
            "HISTORY",
            "a",
        );
    }

    #[test]
    fn validates_unused_bodies_and_exact_versions() {
        let n = body("n", vec![number("out")]);
        let mut n2 = n.clone();
        n2.version = 2;
        let main = Graph {
            nodes: vec![node("x", Op::Call(key("n")), &[])],
        };
        let plan = plan_all(&main, &[n.clone(), n2.clone()]).unwrap();
        assert_eq!(plan.bodies.len(), 2);
        rejects(main.nodes, &[n2], "UNKNOWN_GRAPH");
        rejects(vec![], &[n.clone(), n.clone()], "DUPLICATE_GRAPH");
        rejects(vec![], &[body("missing", vec![])], "OUTPUT");
        let mut invalid = n;
        invalid.stop = Some("out".into());
        rejects(vec![], &[invalid], "STOP");

        let p = param("out", 0, Type::Number);
        reject(vec![p.clone()], "PARAM", "out");
        rejects(
            vec![],
            &[body("x", vec![p, param("b", 0, Type::Number)])],
            "PARAM",
        );
        rejects(
            vec![],
            &[body("x", vec![param("out", usize::MAX, Type::Number)])],
            "PARAM",
        );
    }

    #[test]
    fn sequence_changes_types_but_cleanup_consumes_original() {
        let size = body(
            "size",
            vec![param("a", 0, Type::Array), node("out", Op::Size, &["a"])],
        );
        let identity = body("id", vec![param("out", 0, Type::Number)]);
        let subs = [size, identity];
        let seq = |cleanup| {
            vec![
                node("a", Op::Array, &[]),
                node(
                    "x",
                    Op::Sequence {
                        steps: vec![key("size"), key("id")],
                        cleanup: Some(cleanup),
                    },
                    &["a"],
                ),
                node("y", Op::Subtract, &["x", "x"]),
            ]
        };
        plan_all(
            &Graph {
                nodes: seq(key("size")),
            },
            &subs,
        )
        .unwrap();
        rejects(seq(key("id")), &subs, "TYPE");
        rejects(seq(key("missing")), &subs, "UNKNOWN_GRAPH");
    }

    #[test]
    fn loops_require_typed_state_index_extra_and_stop() {
        let mut b = body(
            "step",
            vec![
                param("extra", 2, Type::Array),
                param("out", 0, Type::Number),
                param("i", 1, Type::Number),
                node("done", Op::Greater, &["i", "out"]),
            ],
        );
        let main = |max_iterations| {
            vec![
                number("n"),
                node("a", Op::Array, &[]),
                node(
                    "f",
                    Op::ForLoop {
                        body: key("step"),
                        early_exit: false,
                    },
                    &["n", "n", "a"],
                ),
                node("h", Op::History, &["f"]),
                node(
                    "w",
                    Op::WhileLoop {
                        body: key("step"),
                        max_iterations,
                    },
                    &["f", "h"],
                ),
            ]
        };
        rejects(main(1), std::slice::from_ref(&b), "STOP");
        b.stop = Some("done".into());
        let subs = std::slice::from_ref(&b);
        plan_all(
            &Graph {
                nodes: main(100_000),
            },
            subs,
        )
        .unwrap();
        for count in [0, 100_001] {
            rejects(main(count), subs, "COUNT");
        }
        let mut misplaced = main(1);
        misplaced[2].inputs.swap(1, 2);
        rejects(misplaced, subs, "TYPE");
        b.output = "extra".into();
        rejects(main(1), &[b], "TYPE");
    }

    #[test]
    fn recursive_cleanup_and_cached_or_uncached_deep_chains() {
        let recursive = body(
            "loop",
            vec![
                number("n"),
                node(
                    "out",
                    Op::Sequence {
                        steps: vec![key("id")],
                        cleanup: Some(key("loop")),
                    },
                    &["n"],
                ),
            ],
        );
        rejects(
            vec![],
            &[recursive, body("id", vec![param("out", 0, Type::Number)])],
            "RECURSION",
        );
        // Leaf-first preparation exercises cached depths, root-first exercises DFS.
        for reverse in [false, true] {
            let id = |i: usize| format!("{:02}", if reverse { 32 - i } else { i });
            let mut defs = vec![body(&id(0), vec![number("out")])];
            for i in 1..=32 {
                defs.push(body(
                    &id(i),
                    vec![node("out", Op::Call(key(&id(i - 1))), &[])],
                ));
            }
            let main = Graph {
                nodes: vec![node("x", Op::Call(key(&id(31))), &[])],
            };
            plan_all(&main, &defs[..32]).unwrap();
            rejects(vec![], &defs, "DEPTH");
        }
    }
}

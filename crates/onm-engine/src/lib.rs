//! Pure, level-synchronous dataflow execution.
#![forbid(unsafe_code)]
mod arithmetic;
#[cfg(not(target_family = "wasm"))]
pub mod channel;
pub mod clock;
mod complex;
pub use complex::{make_complex, split_complex};
mod eval;
pub mod events;
#[cfg(not(target_family = "wasm"))]
pub mod gates;
#[cfg(not(target_family = "wasm"))]
mod serial;
#[cfg(not(target_family = "wasm"))]
pub use serial::{CallCancel, PendingCall, SerialCalls, SerialError};
pub mod input_events;
mod invoke;
pub use invoke::{
    CallResult, invoke_connected, invoke_named, invoke_subgraph, invoke_subgraph_cancellable,
};
#[cfg(not(target_family = "wasm"))]
pub mod periodic;
mod recursive;
pub mod report;
pub use recursive::{RecursiveDef, RecursiveLibrary};
mod regions;
mod rng;
pub use rng::random_uniform;
mod sets;
pub mod spectrum;
pub mod state;
pub mod statistics;
#[cfg(not(target_family = "wasm"))]
pub mod stream;
pub mod table;
#[cfg(not(target_family = "wasm"))]
pub mod task_group;
mod tensor;
mod text;
#[cfg(not(target_family = "wasm"))]
mod timed_call;
#[cfg(not(target_family = "wasm"))]
pub mod timed_region;
#[cfg(not(target_family = "wasm"))]
pub use timed_call::run_timed_subgraph;
mod timeline;
pub mod timing;
pub mod waveform;

use onm_core::{
    Diagnostic, Graph, GraphRef, Node, Op, Project, Subgraph, Tensor, TypedPlan, TypedProgram,
    Value, plan_all_typed, validate_project_typed,
};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

pub const MAX_JOBS: usize = 64;
const BYTE_BUDGET: usize = 64 * 1024 * 1024;
const NODE_BUDGET: usize = 1_000_000;

#[derive(Debug)]
pub struct Measurement {
    pub id: String,
    pub level: usize,
    pub elapsed: Duration,
}
#[derive(Debug)]
pub struct Report {
    pub outputs: BTreeMap<String, Value>,
    pub trace: Vec<Measurement>,
    pub elapsed: Duration,
}
/// A borrowed view valid only while the synchronous debugger callback runs.
/// Before execution, `output` is absent and `elapsed` is zero. After success,
/// `elapsed` includes nested work but excludes time in all debugger callbacks.
#[derive(Debug)]
pub struct DebugEvent<'a> {
    /// None in the main graph.
    pub graph: Option<&'a GraphRef>,
    pub node: &'a Node,
    /// Qualified node ID, with the same format as the execution trace.
    pub path: &'a str,
    pub depth: usize,
    /// Unique invocation number for this run, starting at zero for main.
    pub frame: usize,
    pub level: usize,
    /// Connected inputs, in port order.
    pub inputs: &'a [&'a Value],
    pub output: Option<&'a Value>,
    pub elapsed: Duration,
    /// Cumulative bytes charged to the dynamic budget, including reservations
    /// made for this level. This is not a measure of process memory.
    pub reserved: usize,
}

type Step<'p> = Result<(Cow<'p, Value>, Duration), Diagnostic>;
type Values<'g, 'p> = BTreeMap<&'g str, Cow<'p, Value>>;
type Task<'a> = (&'a Node, Vec<&'a Value>);

/// Retain the Phase 2 API for graphs without a definition library.
pub fn run(graph: &Graph, jobs: usize) -> Result<Report, Diagnostic> {
    execute(graph, &[], plan_all_typed(graph, &[])?, jobs, None)
}

pub fn run_project(project: &Project, jobs: usize) -> Result<Report, Diagnostic> {
    execute(
        &project.graph,
        &project.subgraphs,
        validate_project_typed(project)?,
        jobs,
        None,
    )
}

/// A failed run has no partial outputs. Related failures are ordered by
/// stable scheduler order, followed by failures from unwinding cleanups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFailure {
    pub primary: Diagnostic,
    pub related: Vec<Diagnostic>,
}

impl From<Diagnostic> for RunFailure {
    fn from(primary: Diagnostic) -> Self {
        Self {
            primary,
            related: vec![],
        }
    }
}

/// Collect independent errors on a pure level, even with one worker.
/// The original run_project API keeps its first-error scheduling semantics.
pub fn run_project_detailed(project: &Project, jobs: usize) -> Result<Report, RunFailure> {
    execute_inner(
        &project.graph,
        &project.subgraphs,
        validate_project_typed(project)?,
        jobs,
        None,
        true,
        None,
    )
}

/// Run with cooperative cancellation and observe committed trace entries,
/// including those from cleanup on a failed run. The callback runs on the
/// caller thread, in trace order, after evaluation of the current level.
/// It can request cancellation by setting the shared flag to true.
///
/// Use a fresh flag for each run. Cancellation does not interrupt an active
/// operation or a parallel batch. Entered sequences unwind inside out with
/// cancellation masked for their cleanup graphs. No partial outputs escape.
pub fn run_project_cancellable(
    project: &Project,
    jobs: usize,
    cancel: Arc<AtomicBool>,
    on_step: &mut dyn FnMut(&Measurement),
) -> Result<Report, RunFailure> {
    let control = RunControl {
        cancel,
        on_step,
        cleaning: false,
    };
    execute_inner(
        &project.graph,
        &project.subgraphs,
        validate_project_typed(project)?,
        jobs,
        None,
        true,
        Some(control),
    )
}

struct RunControl<'a> {
    cancel: Arc<AtomicBool>,
    on_step: &'a mut dyn FnMut(&Measurement),
    cleaning: bool,
}

/// Observe a validated project in serial execution order. The observer may
/// pause synchronously; no engine workers run concurrently with the callback.
/// An observer error aborts the debug session immediately, including any
/// remaining graph cleanup nodes. Ordinary evaluation errors still run cleanup.
pub fn debug_project(
    project: &Project,
    observer: &mut dyn FnMut(DebugEvent<'_>) -> Result<(), Diagnostic>,
) -> Result<Report, Diagnostic> {
    debug_session(project, observer, None)
}

/// Observe the same serial debugger together with synchronous frame starts
/// and ends. IDs match DebugEvent::frame, including the main frame at zero.
/// Validation failures do not enter a frame. Both listeners run on the
/// caller's thread and their time is excluded from engine measurements.
pub fn debug_project_with_calls(
    project: &Project,
    observer: &mut dyn FnMut(DebugEvent<'_>) -> Result<(), Diagnostic>,
    calls: &mut dyn FnMut(CallEvent),
) -> Result<Report, Diagnostic> {
    debug_session(project, observer, Some(calls))
}

use onm_core::call_history::{CallEvent, CallStatus};

fn debug_session<'a>(
    project: &Project,
    observer: &'a mut dyn FnMut(DebugEvent<'_>) -> Result<(), Diagnostic>,
    calls: Option<&'a mut dyn FnMut(CallEvent)>,
) -> Result<Report, Diagnostic> {
    execute(
        &project.graph,
        &project.subgraphs,
        validate_project_typed(project)?,
        1,
        Some(Debugger {
            calls,
            frames: Vec::new(),
            observer,
            next_frame: 0,
            depth: 0,
            paused: Duration::ZERO,
            aborted: false,
        }),
    )
}

struct Debugger<'a> {
    calls: Option<&'a mut dyn FnMut(CallEvent)>,
    frames: Vec<u64>,
    observer: &'a mut dyn FnMut(DebugEvent<'_>) -> Result<(), Diagnostic>,
    next_frame: usize,
    depth: usize,
    paused: Duration,
    aborted: bool,
}

impl Debugger<'_> {
    fn start_frame(&mut self, graph: Option<&GraphRef>) -> usize {
        let frame = self.next_frame;
        self.next_frame += 1;
        if let Some(listener) = &mut self.calls {
            let pause = Instant::now();
            let id = frame as u64;
            let parent = self.frames.last().copied();
            self.frames.push(id);
            listener(CallEvent::Start {
                id,
                graph: graph.cloned(),
                parent,
                origin: None,
            });
            self.paused += pause.elapsed();
        }
        frame
    }

    fn finish_frame(&mut self, error: Option<&Diagnostic>) {
        if let Some(listener) = &mut self.calls {
            let pause = Instant::now();
            let id = self.frames.pop().expect("frame entered before exit");
            let status = match error.map(|e| e.code) {
                None => CallStatus::Succeeded,
                Some("CANCELLED") => CallStatus::Cancelled,
                Some(_) => CallStatus::Failed,
            };
            listener(CallEvent::End { id, status });
            self.paused += pause.elapsed();
        }
    }
}

struct Runtime<'a, 'obs> {
    bodies: BTreeMap<GraphRef, (&'a Subgraph, &'a TypedPlan)>,
    trace: Vec<Measurement>,
    collection_steps: usize,
    bytes: usize,
    jobs: usize,
    related: Option<Vec<Diagnostic>>,
    debug: Option<Debugger<'obs>>,
    control: Option<RunControl<'obs>>,
}

impl<'a, 'obs> Runtime<'a, 'obs> {
    fn new(
        defs: &'a [Subgraph],
        program: &'a TypedProgram,
        jobs: usize,
        debug: Option<Debugger<'obs>>,
    ) -> Self {
        let bodies = defs
            .iter()
            .map(|d| {
                let k = d.key();
                let plan = &program.bodies[&k];
                (k, (d, plan))
            })
            .collect();
        Self {
            bodies,
            trace: Vec::new(),
            collection_steps: 0,
            bytes: BYTE_BUDGET,
            related: None,
            jobs,
            debug,
            control: None,
        }
    }
}

fn execute(
    graph: &Graph,
    defs: &[Subgraph],
    program: TypedProgram,
    jobs: usize,
    debug: Option<Debugger<'_>>,
) -> Result<Report, Diagnostic> {
    execute_inner(graph, defs, program, jobs, debug, false, None).map_err(|failure| failure.primary)
}

fn execute_inner<'obs>(
    graph: &Graph,
    defs: &[Subgraph],
    program: TypedProgram,
    jobs: usize,
    debug: Option<Debugger<'obs>>,
    detailed: bool,
    control: Option<RunControl<'obs>>,
) -> Result<Report, RunFailure> {
    if !(1..=MAX_JOBS).contains(&jobs) {
        return Err(Diagnostic::new("JOBS", "").into());
    }
    let start = Instant::now();
    let mut rt = Runtime::new(defs, &program, jobs, debug);
    rt.related = detailed.then(Vec::new);
    rt.control = control;
    rt.checkpoint("")?;
    let main = rt.frame(
        graph,
        &program.main,
        &[],
        "",
        None,
        &regions::IndexedInputs::default(),
    );
    if let Some(debug) = &mut rt.debug {
        debug.finish_frame(main.as_ref().err());
    }
    let mut values = main.map_err(|primary| RunFailure {
        primary,
        related: rt.related.take().unwrap_or_default(),
    })?;
    let outputs = graph
        .nodes
        .iter()
        .filter(|n| matches!(n.op, Op::Display))
        .map(|n| {
            (
                n.id.clone(),
                values
                    .remove(n.id.as_str())
                    .expect("validated display")
                    .into_owned(),
            )
        })
        .collect();
    Ok(Report {
        outputs,
        trace: rt.trace,
        elapsed: start
            .elapsed()
            .saturating_sub(rt.debug.map_or(Duration::ZERO, |d| d.paused)),
    })
}

fn strings_size(values: &[String]) -> usize {
    values.iter().map(|s| s.len() + size_of::<String>()).sum()
}

fn size(value: &Value) -> usize {
    match value {
        Value::Enum(v) => v.type_id.len(),
        Value::Text(s) | Value::IndexOption { index: Some(s) } => s.len(),
        Value::Array(a) => a.len() * 8,
        Value::Typed(x) => x.value.len(),
        Value::Set { set } => strings_size(&set.values),
        Value::BoolSet { bool_set } => std::mem::size_of_val(bool_set.as_slice()),
        Value::Bytes { bytes } => bytes.len(),
        Value::Timestamp { seconds, .. } => seconds.len(),
        Value::Path { text, .. } => text.len(),
        Value::BitSet { bits, .. } => bits.len(),
        Value::Fixed { raw, decimal, .. } => raw.len() + decimal.len(),
        Value::Complex {
            real, imaginary, ..
        } => real.len() + imaginary.len(),
        Value::RngState { method, state, .. } => method.len() + state.len(),
        Value::Vector(v) => strings_size(&v.values),
        Value::BoolTensor { shape, values } => {
            strings_size(shape) + std::mem::size_of_val(values.as_slice())
        }
        Value::Tensor(t) => strings_size(&t.shape) + strings_size(&t.data.values),
        _ => 0,
    }
}

// Secondary values belong to one invocation, including in nested frame calls.
type Ports<'g> = BTreeMap<&'g str, BTreeMap<String, Value>>;

fn port_value<'a>(ports: &'a Ports<'_>, node: &Node, port: &str) -> Option<&'a Value> {
    ports.get(node.inputs.first()?.as_str())?.get(port)
}

// A secondary output is local to the frame and can only be read on a later
// level. If this level fails, its ports are discarded along with its values.
fn local_value<'g>(
    node: &'g Node,
    args: &[&Value],
    ports: &mut Ports<'g>,
    locals: &Values<'_, '_>,
) -> Result<Value, Diagnostic> {
    match &node.op {
        // Only validated, invariant For parameters can be borrowed.
        Op::Index if matches!(locals.get(node.inputs[0].as_str()), Some(Cow::Borrowed(_))) => {
            match args {
                [Value::Array(a), Value::Number(i)] => eval::array_index(a, *i, &node.id),
                _ => eval::eval(node, args),
            }
        }
        Op::SplitTimestamp { epoch } => {
            let [input] = args else {
                return Err(Diagnostic::new("ARITY", &node.id));
            };
            let (seconds, nanos) = waveform::split_timestamp(input, *epoch)
                .map_err(|code| Diagnostic::new(code, &node.id))?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::NANOS_PORT.to_owned(), nanos)]),
            );
            Ok(seconds)
        }
        Op::SplitComplex => {
            let [input] = args else {
                return Err(Diagnostic::new("ARITY", &node.id));
            };
            let (real, imaginary) =
                split_complex(input).map_err(|code| Diagnostic::new(code, &node.id))?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::IMAGINARY_PORT.to_owned(), imaginary)]),
            );
            Ok(real)
        }
        Op::RandomUniform => {
            let [input] = args else {
                return Err(Diagnostic::new("ARITY", &node.id));
            };
            let (sample, state) =
                random_uniform(input).map_err(|code| Diagnostic::new(code, &node.id))?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::STATE_PORT.to_owned(), state)]),
            );
            Ok(sample)
        }
        Op::DivRem { rounding } => {
            let [a, b] = args else {
                return Err(Diagnostic::new("ARITY", &node.id));
            };
            let (quotient, remainder) = arithmetic::div_rem(a, b, *rounding)
                .map_err(|code| Diagnostic::new(code, &node.id))?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::REMAINDER_PORT.to_owned(), remainder)]),
            );
            Ok(quotient)
        }
        Op::TensorStackPadded => {
            let (output, valid) = tensor::stack::padded(args, &node.id)?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::VALID_PORT.to_owned(), valid)]),
            );
            Ok(output)
        }
        Op::TensorMask => {
            let [Value::Tensor(t), Value::BoolTensor { shape, values }] = args else {
                return Err(Diagnostic::new("TYPE", &node.id));
            };
            let (output, indices) = tensor::sampling::mask(t, shape, values, &node.id)?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::INDICES_PORT.to_owned(), indices)]),
            );
            Ok(output)
        }
        Op::TextReplace => {
            let [
                Value::Text(s),
                Value::Text(needle),
                Value::Text(replacement),
            ] = args
            else {
                return Err(Diagnostic::new("TYPE", &node.id));
            };
            let (output, count) = text::replace(s, needle, replacement)
                .map_err(|code| Diagnostic::new(code, &node.id))?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::COUNT_PORT.to_owned(), count)]),
            );
            Ok(output)
        }
        Op::TensorChannels { count } => {
            let [Value::Tensor(t)] = args else {
                return Err(Diagnostic::new("TYPE", &node.id));
            };
            let (first, secondary) = tensor::sampling::channels(t, count, &node.id)?;
            ports.insert(node.id.as_str(), secondary);
            Ok(first)
        }
        Op::TensorExtrema => {
            let [Value::Tensor(t)] = args else {
                return Err(Diagnostic::new("TYPE", &node.id));
            };
            let (maximum, secondary) = tensor::ordering::extrema(t, &node.id)?;
            ports.insert(node.id.as_str(), secondary);
            Ok(maximum)
        }
        Op::TensorDelete { .. } | Op::TensorSplit { .. } => {
            let [Value::Tensor(t)] = args else {
                return Err(Diagnostic::new("TYPE", &node.id));
            };
            let (output, removed) = tensor::ranges::remove(&node.op, t, &node.id)?;
            ports.insert(
                node.id.as_str(),
                BTreeMap::from([(onm_core::REMOVED_PORT.to_owned(), removed)]),
            );
            Ok(output)
        }
        Op::Port { id } => {
            let value =
                port_value(ports, node, id).ok_or_else(|| Diagnostic::new("OUTPUT", &node.id))?;
            eval::copy_value(value, &node.id)
        }
        _ => eval::eval(node, args),
    }
}

// Reserve dynamic result storage before parallel fan-out.
fn allocation(node: &Node, args: &[&Value]) -> usize {
    match (&node.op, args) {
        (Op::EnumSelect { definition, .. }, _) => definition.type_id.len(),
        (Op::EnumCase { arms, default, .. }, [Value::Enum(v)]) => {
            arms.get(&v.id).or(default.as_ref()).map_or(0, size)
        }
        (Op::BoolTensor { shape, values }, _) => {
            strings_size(shape) + std::mem::size_of_val(values.as_slice())
        }
        (Op::TensorMask, [Value::Tensor(t), Value::BoolTensor { values, .. }]) => {
            tensor::sampling::mask_allocation(t, values)
        }
        (Op::Constant(v), _) => size(v),
        (Op::MakeSet, [input]) => sets::allocation(input),
        (Op::ToBytes, [Value::Tensor(t)]) => t.data.values.len(),
        (Op::FromBytes, [Value::Bytes { bytes }]) => tensor::from_bytes_allocation(bytes),
        (Op::Timestamp { .. }, _) => 20,
        (Op::SplitTimestamp { .. }, _) => 20 + 9 + onm_core::NANOS_PORT.len(),
        (Op::Path { .. }, [Value::Text(input)]) => input.len(),
        (Op::BitSet { width }, _) => match onm_core::check_bit_width(*width) {
            Ok(bytes) => bytes,
            Err("LIMIT") => BYTE_BUDGET + 1,
            Err(_) => 0,
        },
        // Raw integer and decimal integer part each need at most 20 bytes,
        // plus a decimal point and up to 63 exact fractional digits.
        (Op::FixedPoint { .. }, _) => 20 + 20 + 1 + 63,
        (Op::TensorStack, _) => tensor::stack::allocation(args, false),
        (Op::TensorStackPadded, _) => tensor::stack::allocation(args, true),
        (Op::MakeComplex, [real, imaginary]) => complex::make_allocation(real, imaginary),
        (Op::SplitComplex, [Value::Complex { dtype, .. }]) => complex::split_allocation(*dtype),
        (Op::RngState { method, state, .. }, _) => method.len() + state.len(),
        (Op::RandomUniform, _) => onm_core::RNG_METHOD.len() + 20 + onm_core::STATE_PORT.len(),
        (Op::DivRem { .. }, _) => 2 * 20 + onm_core::REMAINDER_PORT.len(),
        (Op::Absolute | Op::Negate | Op::Reciprocal, [x]) => arithmetic::unary_allocation(x),
        (Op::Clamp, [x, lo, hi]) => arithmetic::clamp_allocation(x, lo, hi),
        (Op::Select, [Value::Bool(condition), yes, no]) => {
            arithmetic::select_allocation(*condition, yes, no)
        }
        (Op::Case { arms, default }, [Value::Text(key)]) => size(arms.get(key).unwrap_or(default)),
        (
            Op::TextReplace,
            [
                Value::Text(s),
                Value::Text(needle),
                Value::Text(replacement),
            ],
        ) => text::replace_allocation(s, needle, replacement),
        (Op::TextCase { direction }, [Value::Text(s)]) => {
            text::case_size(s, direction).unwrap_or(BYTE_BUDGET + 1)
        }
        (Op::TextTrim { edge }, [Value::Text(s)]) => text::trim(s, edge).len(),
        (Op::Concat | Op::Display, _) => args.iter().map(|v| size(v)).sum(),
        (Op::Append, [array, x]) => size(array) + 8 + size(x) + size_of::<String>(),
        (Op::Array, _) => args.len() * 8,
        (Op::Reshape { shape }, [Value::Vector(data) | Value::Tensor(Tensor { data, .. })]) => {
            strings_size(shape) + strings_size(&data.values)
        }
        (Op::NdIndex { indices }, [Value::Tensor(t)]) => tensor::allocation(t, indices),
        (Op::TensorChannels { count }, [Value::Tensor(t)]) => {
            tensor::sampling::channels_allocation(t, count)
        }
        (Op::TensorStride, [Value::Tensor(t), start, step]) => {
            tensor::sampling::stride_allocation(t, start, step)
        }
        (Op::TensorExtrema, [Value::Tensor(t)]) => tensor::ordering::extrema_allocation(t),
        (Op::TensorDelete { .. } | Op::TensorSplit { .. }, [Value::Tensor(t)]) => {
            tensor::ranges::removal_allocation(&node.op, t)
        }
        (Op::TensorSlice { starts, counts }, [Value::Tensor(t)]) => {
            tensor::ranges::slice_allocation(t, starts, counts)
        }
        (
            Op::TensorInsert { .. } | Op::TensorConcat { .. },
            [Value::Tensor(a), Value::Tensor(b)],
        ) => tensor::ranges::join_allocation(&node.op, a, b),
        (Op::TensorFill { shape }, [value]) => tensor::fill_allocation(shape, value),
        (Op::TensorReplace { indices }, [Value::Tensor(t), value]) => {
            tensor::replace_allocation(t, indices, value)
        }
        (Op::TensorReverse { axis }, [value @ Value::Tensor(t)])
            if tensor::reverse_axis(t, axis).is_some() =>
        {
            size(value)
        }
        (Op::TensorSort { .. } | Op::TensorUnique, [value @ Value::Tensor(t)]) => {
            // Reserve a full-size result even if some duplicates may be removed.
            size(value) + tensor::ordering::scratch(t)
        }
        (Op::TensorShape, [Value::Tensor(t)]) => strings_size(&t.shape),
        (Op::Transpose | Op::TensorRotate { .. }, [tensor @ Value::Tensor(_)]) => size(tensor),
        // Vector<u8> stores decimal strings, at most three digits per byte.
        (Op::Utf8Encode, [Value::Text(s)]) => s.len() * (size_of::<String>() + 3),
        (Op::Utf8Decode, [Value::Vector(v)]) => v.values.len(),
        // Decimal integers up to i64/u64, including the Some branch of index options.
        (
            Op::BitAnd
            | Op::BitXor
            | Op::BitNot
            | Op::BitShift { .. }
            | Op::BitRotate { .. }
            | Op::BitExtract
            | Op::ScalarCount
            | Op::Utf8Size
            | Op::SetCount
            | Op::TensorCount
            | Op::TextFind
            | Op::TensorFind,
            _,
        ) => 20,
        // Invalid ranges allocate no output. Evaluation reports the precise
        // error in ordinary graph order, including in detailed parallel runs.
        (Op::TextSlice, [Value::Text(s), start, count]) => {
            text::text_slice(s, start, count).map_or(0, str::len)
        }
        (Op::ByteSlice, [Value::Vector(v), start, count]) => text::byte_slice(v, start, count)
            .map_or(0, |slice| {
                slice.iter().map(|s| size_of::<String>() + s.len()).sum()
            }),
        _ => 0,
    }
}
fn leaf((node, args): &Task<'_>) -> Step<'static> {
    let t = Instant::now();
    eval::eval(node, args).map(|v| (Cow::Owned(v), t.elapsed()))
}
fn parallel(tasks: &[Task<'_>], jobs: usize) -> Result<Vec<Step<'static>>, Diagnostic> {
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for chunk in tasks.chunks(tasks.len().div_ceil(jobs)) {
            let h = thread::Builder::new()
                .spawn_scoped(scope, move || chunk.iter().map(leaf).collect::<Vec<_>>())
                .map_err(|_| Diagnostic::new("WORKER", &chunk[0].0.id))?;
            handles.push(h);
        }
        let mut results = Vec::with_capacity(tasks.len());
        for handle in handles {
            results.extend(handle.join().map_err(|_| Diagnostic::new("WORKER", ""))?);
        }
        Ok(results)
    })
}

impl Runtime<'_, '_> {
    fn checkpoint(&self, id: &str) -> Result<(), Diagnostic> {
        if self
            .control
            .as_ref()
            .is_some_and(|control| !control.cleaning && control.cancel.load(Ordering::Acquire))
        {
            return Err(Diagnostic::new("CANCELLED", id));
        }
        Ok(())
    }

    fn reserve(&mut self, bytes: usize, id: &str) -> Result<(), Diagnostic> {
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or_else(|| Diagnostic::new("LIMIT", id))?;
        Ok(())
    }

    // Each invocation owns its node values and history. Nested calls reuse the
    // validated plan, never the preceding invocation's locals or thread pool.
    fn frame<'g, 'p>(
        &mut self,
        graph: &'g Graph,
        plan: &TypedPlan,
        params: &[&Value],
        prefix: &str,
        graph_ref: Option<&GraphRef>,
        indexed: &regions::IndexedInputs<'p>,
    ) -> Result<Values<'g, 'p>, Diagnostic> {
        let frame = self
            .debug
            .as_mut()
            .map_or(0, |debug| debug.start_frame(graph_ref));
        let mut values = Values::new();
        let mut ports = Ports::new();
        let mut timings: BTreeMap<&str, timing::Snapshot> = BTreeMap::new();
        let mut snapshots: BTreeMap<&str, timeline::Snapshot> = BTreeMap::new();
        let mut iterations: BTreeMap<&str, u32> = graph
            .nodes
            .iter()
            .filter(|n| matches!(n.op, Op::Iterations))
            .map(|n| (n.inputs[0].as_str(), 0))
            .collect();
        let mut loop_outputs: BTreeMap<&str, regions::LoopOutputs<'_>> = BTreeMap::new();
        for (index, node) in graph.nodes.iter().enumerate() {
            match &node.op {
                Op::History => {
                    loop_outputs.entry(&node.inputs[0]).or_default().history = Some(Vec::new());
                }
                Op::Collect { value, accept } => {
                    // The validated type is known even when the first iteration
                    // is never entered or every acceptance flag is false.
                    let samples = match plan.collect_types.get(&index) {
                        Some(onm_core::Type::Array) => Value::Array(Vec::new()),
                        Some(onm_core::Type::BoolTensor { rank: 1 }) => Value::BoolTensor {
                            shape: Vec::new(),
                            values: Vec::new(),
                        },
                        Some(onm_core::Type::Vector(dtype)) => Value::Vector(onm_core::Vector {
                            dtype: *dtype,
                            values: Vec::new(),
                        }),
                        _ => return Err(Diagnostic::new("TYPE", &format!("{prefix}{}", node.id))),
                    };
                    loop_outputs
                        .entry(&node.inputs[0])
                        .or_default()
                        .collectors
                        .insert(
                            &node.id,
                            regions::Collector {
                                value: value.as_deref(),
                                accept,
                                samples,
                            },
                        );
                }
                _ => {}
            }
        }
        for (level, indices) in plan.schedule.levels.iter().enumerate() {
            self.checkpoint(prefix)?;
            let mut tasks = Vec::with_capacity(indices.len());
            let mut independent = true;
            let mut uses_ports = false;
            for &index in indices {
                let node = &graph.nodes[index];
                let args: Vec<_> = node
                    .inputs
                    .iter()
                    .map(|id| values[id.as_str()].as_ref())
                    .collect();
                uses_ports |= matches!(
                    node.op,
                    Op::Port { .. }
                        | Op::TensorDelete { .. }
                        | Op::TensorSplit { .. }
                        | Op::SplitTimestamp { .. }
                        | Op::SplitComplex
                        | Op::RandomUniform
                        | Op::DivRem { .. }
                        | Op::TensorStackPadded
                        | Op::TensorMask
                        | Op::TextReplace
                        | Op::TensorChannels { .. }
                        | Op::TensorExtrema
                );
                independent &= !matches!(
                    node.op,
                    Op::Periodic(_)
                        | Op::TimingTap { .. }
                        | Op::Pipeline(_)
                        | Op::StreamTap { .. }
                        | Op::Call(_)
                        | Op::Branch { .. }
                        | Op::TextBranch { .. }
                        | Op::Sequence { .. }
                        | Op::WhileLoop { .. }
                        | Op::ForLoop { .. }
                        | Op::Collect { .. }
                        | Op::Iterations
                        | Op::History
                        | Op::Param { .. }
                );
                // A port reads a secondary output, whose size can differ
                // from the primary input. Reserve its clone before debugging.
                let bytes = match &node.op {
                    Op::Port { id } => port_value(&ports, node, id).map_or(0, size),
                    Op::Collect { .. } => loop_outputs
                        .get(node.inputs[0].as_str())
                        .and_then(|outputs| outputs.collectors.get(node.id.as_str()))
                        .map_or(0, regions::Collector::shape_bytes),
                    _ => allocation(node, &args),
                };
                self.reserve(bytes + prefix.len() + node.id.len(), &node.id)
                    .map_err(|mut error| {
                        error.node.insert_str(0, prefix);
                        error
                    })?;
                tasks.push((node, args));
            }
            let mut results: Vec<Step<'p>> = Vec::with_capacity(tasks.len());
            if independent && !uses_ports && self.jobs > 1 && tasks.len() > 1 && prefix.is_empty() {
                results = parallel(&tasks, self.jobs)?;
            } else if independent && self.related.is_some() && tasks.len() > 1 {
                // Only the frame owner touches its port map. Evaluate each
                // independent node once and aggregate errors in plan order,
                // including levels mixing secondary outputs and other operators.
                for (node, args) in &tasks {
                    let t = Instant::now();
                    results.push(
                        local_value(node, args, &mut ports, &values)
                            .map(|v| (Cow::Owned(v), t.elapsed())),
                    );
                }
            } else {
                for (node, args) in &tasks {
                    let t = Instant::now();
                    let id = format!("{prefix}{}", node.id);
                    self.checkpoint(&id)?;
                    let notify = |rt: &mut Self, output: Option<&Value>, elapsed| {
                        if let Some(debug) = &mut rt.debug {
                            let event = DebugEvent {
                                graph: graph_ref,
                                node,
                                path: &id,
                                depth: debug.depth,
                                frame,
                                level,
                                inputs: args,
                                output,
                                elapsed,
                                reserved: BYTE_BUDGET - rt.bytes,
                            };
                            let pause = Instant::now();
                            let status = (debug.observer)(event);
                            debug.paused += pause.elapsed();
                            debug.aborted = status.is_err();
                            status?;
                        }
                        Ok::<(), Diagnostic>(())
                    };
                    // Measure the change in the shared pause counter, so nested
                    // callbacks are excluded from every enclosing operation.
                    let paused = self.debug.as_ref().map(|debug| debug.paused);
                    notify(self, None, Duration::ZERO)?;
                    let result = match &node.op {
                        Op::Periodic(config) => {
                            let Value::Array(work) = args[0] else {
                                return Err(Diagnostic::new("TYPE", &id));
                            };
                            // Reserve all per-run series before allocating. Move the starts
                            // to the output and keep only the monitor data in this frame.
                            self.reserve((work.len() * 5 + 1) * size_of::<f64>(), &id)?;
                            let mut snapshot = timing::simulate(work, config)
                                .map_err(|code| Diagnostic::new(code, &id))?;
                            let starts = std::mem::take(&mut snapshot.starts);
                            timings.insert(node.id.as_str(), snapshot);
                            Ok(Cow::Owned(Value::Array(starts)))
                        }
                        Op::TimingTap { field } => {
                            use onm_core::TimingField::*;
                            let snap = timings
                                .get(node.inputs[0].as_str())
                                .ok_or_else(|| Diagnostic::new("TIME_SOURCE", &id))?;
                            let data = match field {
                                Intervals => &snap.intervals,
                                Jitter => &snap.jitter,
                                MaxJitter => &snap.max_jitter,
                                Overrun => &snap.overrun,
                                Skipped => &snap.skipped,
                            };
                            self.reserve(data.len() * size_of::<f64>(), &id)?;
                            Ok(Cow::Owned(Value::Array(data.clone())))
                        }
                        Op::Pipeline(config) => {
                            let Value::Array(samples) = args[0] else {
                                return Err(Diagnostic::new("TYPE", &id));
                            };
                            // Charge four monitor arrays and the recorded result before allocation.
                            self.reserve(samples.len() * 5 * size_of::<f64>(), &id)?;
                            let snapshot = timeline::simulate(samples, config)
                                .map_err(|code| Diagnostic::new(code, &id))?;
                            snapshots.insert(node.id.as_str(), snapshot);
                            Ok(Cow::Owned(Value::Array(samples.clone())))
                        }
                        Op::StreamTap { field } => {
                            use onm_core::StreamField::*;
                            let snap = snapshots
                                .get(node.inputs[0].as_str())
                                .ok_or_else(|| Diagnostic::new("SYNC_SOURCE", &id))?;
                            let data = match field {
                                Latest => &snap.latest,
                                Versions => &snap.versions,
                                Depth => &snap.depth,
                                WaitMs => &snap.wait_ms,
                            };
                            self.reserve(data.len() * size_of::<f64>(), &id)?;
                            Ok(Cow::Owned(Value::Array(data.clone())))
                        }
                        Op::Param { index, default, .. } => {
                            let value = params
                                .get(*index)
                                .copied()
                                .or(default.as_ref())
                                .ok_or_else(|| Diagnostic::new("ARITY", &id))?;
                            if let Some(array) = indexed.get(&node.id) {
                                Ok(Cow::Borrowed(array))
                            } else {
                                self.reserve(size(value), &id)?;
                                eval::copy_value(value, &id).map(Cow::Owned)
                            }
                        }
                        Op::Call(key) => {
                            let called = self.call(key, args, &id)?;
                            ports.insert(node.id.as_str(), called.exports);
                            Ok(Cow::Owned(called.output))
                        }
                        Op::Branch {
                            when_true,
                            when_false,
                        } => {
                            let [Value::Bool(selector), rest @ ..] = args.as_slice() else {
                                return Err(Diagnostic::new("TYPE", &id));
                            };
                            let target = if *selector { when_true } else { when_false };
                            Ok(Cow::Owned(self.call(target, rest, &id)?.output))
                        }
                        Op::TextBranch { arms, default } => {
                            let [Value::Text(key), rest @ ..] = args.as_slice() else {
                                return Err(Diagnostic::new("TYPE", &id));
                            };
                            let target = arms.get(key).unwrap_or(default);
                            Ok(Cow::Owned(self.call(target, rest, &id)?.output))
                        }
                        Op::Sequence { steps, cleanup } => self
                            .sequence(steps, cleanup.as_ref(), args[0], &id)
                            .map(Cow::Owned),
                        Op::WhileLoop {
                            body,
                            max_iterations,
                        } => self
                            .repeat(
                                body,
                                args,
                                *max_iterations,
                                regions::LoopMode::While,
                                &mut regions::LoopOutputs::default(),
                                &id,
                            )
                            .map(|(state, _)| Cow::Owned(state)),
                        Op::ForLoop { body, early_exit } => {
                            let Value::Number(n) = args[0] else {
                                return Err(Diagnostic::new("TYPE", &id));
                            };
                            if !(0.0..=100_000.0).contains(n) || n.fract() != 0.0 {
                                return Err(Diagnostic::new("COUNT", &id));
                            }
                            let mode = if *early_exit {
                                regions::LoopMode::ForWithStop
                            } else {
                                regions::LoopMode::For
                            };
                            let (state, completed) = self.repeat(
                                body,
                                &args[1..],
                                *n as u32,
                                mode,
                                loop_outputs.entry(node.id.as_str()).or_default(),
                                &id,
                            )?;
                            if let Some(slot) = iterations.get_mut(node.id.as_str()) {
                                *slot = completed;
                            }
                            Ok(Cow::Owned(state))
                        }
                        Op::Iterations => {
                            let n = iterations[node.inputs[0].as_str()];
                            Ok(Cow::Owned(Value::Number(f64::from(n))))
                        }
                        Op::Collect { .. } => {
                            let collector = loop_outputs
                                .get_mut(node.inputs[0].as_str())
                                .and_then(|outputs| outputs.collectors.remove(node.id.as_str()))
                                .ok_or_else(|| Diagnostic::new("COLLECT", &id))?;
                            Ok(Cow::Owned(collector.finish()))
                        }
                        Op::History => {
                            let a = loop_outputs[node.inputs[0].as_str()]
                                .history
                                .as_ref()
                                .expect("validated history");
                            self.reserve(a.len() * 8, &id)?;
                            Ok(Cow::Owned(Value::Array(a.clone())))
                        }
                        _ => local_value(node, args, &mut ports, &values)
                            .map(Cow::Owned)
                            .map_err(|mut error| {
                                // Retain details such as the invalid UTF-8 byte offset.
                                error.node.insert_str(0, prefix);
                                error
                            }),
                    }?;
                    let mut elapsed = t.elapsed();
                    if let (Some(debug), Some(before)) = (&self.debug, paused) {
                        elapsed = elapsed.saturating_sub(debug.paused - before);
                        notify(self, Some(&result), elapsed)?;
                    }
                    results.push(Ok((result, elapsed)));
                }
            }
            if let Some(related) = &mut self.related {
                // Independent nodes have no explicit input ordering. The
                // schedule and parallel joins preserve stable ID order even
                // when a v2 save reorders the graph's node array.
                if results.iter().any(Result::is_err) {
                    let mut failures = results.into_iter().filter_map(Result::err).map(|mut e| {
                        if !prefix.is_empty() {
                            e.node.insert_str(0, prefix);
                        }
                        e
                    });
                    let primary = failures.next().expect("failed level");
                    related.extend(failures);
                    return Err(primary);
                }
            }
            // Commit the whole completed level before acting on a cancellation
            // from its observer, including when workers finished out of order.
            let start = self.trace.len();
            for (&index, result) in indices.iter().zip(results) {
                let id = &graph.nodes[index].id;
                let (value, elapsed) = result?;
                if self.trace.len() + self.collection_steps >= NODE_BUDGET {
                    return Err(Diagnostic::new("LIMIT", &format!("{prefix}{id}")));
                }
                values.insert(id, value);
                self.trace.push(Measurement {
                    id: format!("{prefix}{id}"),
                    level,
                    elapsed,
                });
            }
            if let Some(control) = &mut self.control {
                for step in &self.trace[start..] {
                    (control.on_step)(step);
                }
                if let Some(last) = self.trace.last() {
                    self.checkpoint(&last.id)?;
                }
            }
        }
        Ok(values)
    }
}

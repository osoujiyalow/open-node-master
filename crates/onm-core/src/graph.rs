use crate::{Kind, PathStyle, Rounding, Scalar, Vector};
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

/// Time units in graph configurations and outputs are integral microseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitMode {
    Relative,
    Boundary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Periodic {
    pub mode: WaitMode,
    pub period_us: u32,
    pub offset_us: u32,
}
impl Periodic {
    pub fn valid(&self) -> bool {
        (1..=60_000_000).contains(&self.period_us) && self.offset_us <= 60_000_000
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimingField {
    Intervals,
    Jitter,
    MaxJitter,
    Overrun,
    Skipped,
}

/// Deterministic, virtual-clock model of a bounded recorder and latest-value display.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pipeline {
    pub capacity: u32,
    pub period_ms: u32,
    pub service_ms: u32,
    pub timeout_ms: u32,
    pub display_every: u32,
}
impl Pipeline {
    pub fn valid(&self) -> bool {
        (1..=65_536).contains(&self.capacity)
            && (1..=60_000).contains(&self.period_ms)
            && self.service_ms <= 60_000
            && self.timeout_ms <= 60_000
            && self.display_every <= 1_000_000
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamField {
    Latest,
    Versions,
    Depth,
    WaitMs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    Ascending,
    Descending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseDirection {
    Upper,
    Lower,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrimEdge {
    Start,
    End,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BitDirection {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    Row,
    Column,
}

impl SplitDirection {
    pub fn axis(self) -> usize {
        match self {
            Self::Row => 0,
            Self::Column => 1,
        }
    }
}

/// Secondary output of TensorDelete and TensorSplit. Call exports remain independent.
pub const REMOVED_PORT: &str = "removed";

/// TensorExtrema returns the maximum on the primary output.
pub const MAX_INDEX_PORT: &str = "max_index";
pub const MIN_PORT: &str = "min";
pub const MIN_INDEX_PORT: &str = "min_index";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrigFunction {
    Asin,
    Acos,
    Atan,
}

/// Reproducible simulation only. Never use this generator for secrets.
pub const RNG_METHOD: &str = "splitmix64";
pub const RNG_VERSION: u32 = 1;
pub const STATE_PORT: &str = "state";

/// External seconds since January 1 at midnight UTC of the named year.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeEpoch {
    Unix1970,
    Legacy1904,
}

/// SplitTimestamp returns whole seconds on its primary output.
pub const NANOS_PORT: &str = "nanos";

/// SplitComplex returns the real component on its primary output.
pub const IMAGINARY_PORT: &str = "imaginary";

/// DivRem returns the quotient on its primary output.
pub const REMAINDER_PORT: &str = "remainder";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotientRounding {
    #[default]
    TowardZero,
    Floor,
}

/// Number of non-overlapping matches in the original text.
pub const COUNT_PORT: &str = "count";

/// True at original elements and false at positions supplied by padding.
pub const VALID_PORT: &str = "valid";

/// Original positions of the elements selected by TensorMask.
pub const INDICES_PORT: &str = "indices";

fn include_endpoint() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Op {
    Constant(Value),
    Periodic(Periodic),
    TimingTap {
        field: TimingField,
    },
    Pipeline(Pipeline),
    StreamTap {
        field: StreamField,
    },
    Cast {
        dtype: Kind,
        #[serde(default)]
        rounding: Rounding,
    },
    Acquire {
        plan: serde_json::Value,
        channel: usize,
    },
    Param {
        index: usize,
        ty: Type,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<Value>,
    },
    Call(GraphRef),
    /// Input zero selects a body. Remaining inputs supply its positional arguments.
    Branch {
        when_true: GraphRef,
        when_false: GraphRef,
    },
    /// Match the selector exactly, without case folding or Unicode normalization.
    TextBranch {
        #[serde(deserialize_with = "crate::project::unique_map")]
        arms: BTreeMap<String, GraphRef>,
        default: GraphRef,
    },
    Port {
        id: String,
    },
    ForLoop {
        body: GraphRef,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        early_exit: bool,
    },
    Collect {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        value: Option<String>,
        accept: String,
    },
    Iterations,
    History,
    WhileLoop {
        body: GraphRef,
        max_iterations: u32,
    },
    Sequence {
        steps: Vec<GraphRef>,
        cleanup: Option<GraphRef>,
    },
    Array,
    ArrayTripCount {
        #[serde(default)]
        shortest: bool,
    },
    Size,
    Index,
    Append,
    Sum,
    Subtract,
    Add,
    Multiply,
    Divide,
    DivRem {
        #[serde(default)]
        rounding: QuotientRounding,
    },
    Negate,
    Absolute,
    Reciprocal,
    Power,
    Sqrt,
    /// One input computes ln(x). A second input specifies the base.
    Log,
    Exp,
    Sin,
    Cos,
    Tan,
    InverseTrig {
        function: TrigFunction,
    },
    RoundEven,
    Ceil,
    Floor,
    RandomUniform,
    RngState {
        method: String,
        version: u32,
        state: String,
    },
    FixedPoint {
        fraction_bits: u8,
    },
    BitSet {
        width: u32,
    },
    Path {
        style: PathStyle,
    },
    Timestamp {
        epoch: TimeEpoch,
    },
    SplitTimestamp {
        epoch: TimeEpoch,
    },
    MakeComplex,
    SplitComplex,
    Equal,
    NotEqual,
    Greater,
    Less,
    GreaterEqual,
    LessEqual,
    InRange {
        #[serde(default = "include_endpoint")]
        include_lower: bool,
        #[serde(default = "include_endpoint")]
        include_upper: bool,
    },
    Clamp,
    Select,
    BoolAnd,
    BoolOr,
    BoolXor,
    BoolNot,
    BitAnd,
    BitXor,
    BitNot,
    BitShift {
        direction: BitDirection,
    },
    BitRotate {
        direction: BitDirection,
    },
    BitExtract,
    Concat,
    Length,
    ByteLength,
    ToBytes,
    FromBytes,
    Utf8Encode,
    Utf8Decode,
    TextSlice,
    TextFind,
    TextReplace,
    TextCase {
        direction: CaseDirection,
    },
    TextTrim {
        edge: TrimEdge,
    },
    ByteSlice,
    BoolTensor {
        shape: Vec<String>,
        values: Vec<bool>,
    },
    MakeSet,
    SetCount,
    SetContains,
    BoolAll,
    TensorMask,
    TensorStack,
    TensorStackPadded,
    TensorFill {
        shape: Vec<String>,
    },
    TensorReplace {
        indices: Vec<String>,
    },
    TensorReverse {
        axis: String,
    },
    TensorSlice {
        starts: Vec<String>,
        /// One entry per axis. None means through the end, not a count of zero.
        counts: Vec<Option<String>>,
    },
    TensorInsert {
        position: String,
    },
    TensorConcat {
        axis: String,
    },
    TensorSort {
        order: SortOrder,
    },
    TensorRotate {
        shift: String,
    },
    TensorUnique,
    TensorDelete {
        start: String,
        count: String,
    },
    TensorSplit {
        direction: SplitDirection,
        position: String,
    },
    TensorStride,
    TensorChannels {
        count: String,
    },
    TensorExtrema,
    TensorFind,
    TensorShape,
    TensorCount,
    Transpose,
    Reshape {
        shape: Vec<String>,
    },
    NdIndex {
        indices: Vec<Option<String>>,
    },
    ScalarCount,
    Utf8Size,
    EnumSelect {
        definition: crate::enumeration::EnumDefinition,
        selected: u32,
    },
    EnumCase {
        type_id: String,
        #[serde(deserialize_with = "crate::enumeration::read_arms")]
        arms: BTreeMap<u32, Value>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::enumeration::read_default"
        )]
        default: Option<Value>,
    },
    Case {
        #[serde(deserialize_with = "crate::project::unique_map")]
        arms: BTreeMap<String, Value>,
        default: Value,
    },
    Display,
}

/// Row-major runtime data. Shape strings preserve all u64 dimensions in JSON.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tensor {
    pub shape: Vec<String>,
    pub data: Vector,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// Only a checked EnumSelect constructs a runtime enum, never a raw constant.
    #[serde(skip_deserializing)]
    Enum(crate::enumeration::EnumValue),
    /// Constructed by tensor operations, never read as an unchecked constant.
    #[serde(skip_deserializing)]
    Tensor(Tensor),
    #[serde(skip_deserializing)]
    BoolTensor {
        shape: Vec<String>,
        values: Vec<bool>,
    },
    /// Only a validated resume node or a generator can create a state.
    #[serde(skip_deserializing)]
    RngState {
        method: String,
        version: u32,
        state: String,
    },
    /// The raw integer and exact decimal share a validated binary scale.
    #[serde(skip_deserializing)]
    Fixed {
        dtype: Kind,
        fraction_bits: u8,
        raw: String,
        decimal: String,
    },
    /// Most significant bit first. Position zero is the final character.
    #[serde(skip_deserializing)]
    BitSet {
        width: u32,
        bits: String,
    },
    /// The original text is retained, including parent segments.
    #[serde(skip_deserializing)]
    Path {
        text: String,
        style: PathStyle,
        absolute: bool,
    },
    /// Whole Unix seconds are signed decimal text to preserve i64 precision.
    /// Nanos is always the nonnegative remainder, including before 1970.
    #[serde(skip_deserializing)]
    Timestamp {
        seconds: String,
        nanos: u32,
    },
    /// Arbitrary octets. No decoding or terminating zero is implied.
    #[serde(skip_deserializing)]
    Bytes {
        bytes: Vec<u8>,
    },
    /// Set members are strictly increasing in numeric order. Integer
    /// spellings are canonical decimal, and false precedes true.
    #[serde(skip_deserializing)]
    Set {
        set: Vector,
    },
    #[serde(skip_deserializing)]
    BoolSet {
        bool_set: Vec<bool>,
    },
    /// Runtime-only components retain their original floating precision.
    #[serde(skip_deserializing)]
    Complex {
        dtype: Kind,
        real: String,
        imaginary: String,
    },
    /// Searches distinguish no match from an exact position, including zero.
    /// Decimal text preserves all u64 indices through JSON and JavaScript.
    #[serde(skip_deserializing)]
    IndexOption {
        index: Option<String>,
    },
    Number(f64),
    Typed(Scalar),
    Vector(Vector),
    Bool(bool),
    Text(String),
    Array(Vec<f64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Type {
    #[serde(skip_deserializing)]
    Enum,
    #[serde(skip_deserializing)]
    IndexOption,
    #[serde(skip_deserializing)]
    Complex(Kind),
    #[serde(skip_deserializing)]
    Set(Kind),
    #[serde(skip_deserializing)]
    BoolSet,
    #[serde(skip_deserializing)]
    Bytes,
    #[serde(skip_deserializing)]
    Timestamp,
    #[serde(skip_deserializing)]
    Path,
    #[serde(skip_deserializing)]
    BitSet {
        width: u32,
    },
    #[serde(skip_deserializing)]
    Fixed {
        dtype: Kind,
        fraction_bits: u8,
    },
    #[serde(skip_deserializing)]
    RngState,
    #[serde(skip_deserializing)]
    BoolTensor {
        rank: usize,
    },
    Number,
    Scalar(Kind),
    Vector(Kind),
    Tensor {
        dtype: Kind,
        rank: usize,
    },
    Bool,
    Text,
    Array,
}
impl Value {
    pub fn ty(&self) -> Type {
        match self {
            Self::Typed(s) => s.dtype.scalar(),
            Self::Vector(v) => Type::Vector(v.dtype),
            Self::Tensor(t) => Type::Tensor {
                dtype: t.data.dtype,
                rank: t.shape.len(),
            },
            Self::BoolTensor { shape, .. } => Type::BoolTensor { rank: shape.len() },
            Self::RngState { .. } => Type::RngState,
            Self::Fixed {
                dtype,
                fraction_bits,
                ..
            } => Type::Fixed {
                dtype: *dtype,
                fraction_bits: *fraction_bits,
            },
            Self::BitSet { width, .. } => Type::BitSet { width: *width },
            Self::Path { .. } => Type::Path,
            Self::Timestamp { .. } => Type::Timestamp,
            Self::Bytes { .. } => Type::Bytes,
            Self::Set { set } => Type::Set(set.dtype),
            Self::BoolSet { .. } => Type::BoolSet,
            Self::Complex { dtype, .. } => Type::Complex(*dtype),
            Self::Enum(_) => Type::Enum,
            Self::IndexOption { .. } => Type::IndexOption,
            Self::Number(_) => Type::Number,
            Self::Text(_) => Type::Text,
            Self::Array(_) => Type::Array,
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

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphRef {
    pub id: String,
    pub version: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Subgraph {
    pub id: String,
    pub version: u32,
    pub graph: Graph,
    /// Local producer published as this definition's main result.
    pub output: String,
    /// Additional public producers. Private nodes cannot be wired by callers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exports: Vec<String>,
    /// Optional local boolean producer used for post-test loops.
    pub stop: Option<String>,
}
impl Subgraph {
    pub fn key(&self) -> GraphRef {
        GraphRef {
            id: self.id.clone(),
            version: self.version,
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Program {
    pub main: Plan,
    pub bodies: BTreeMap<GraphRef, Plan>,
}

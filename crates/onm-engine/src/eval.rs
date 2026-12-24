use crate::text;
use onm_core::{Diagnostic, Kind, Node, Op, Tensor, Value, Vector, tensor_size};

pub(super) const MAX_TEXT_BYTES: usize = 16 * 1024 * 1024;
pub(super) const MAX_ARRAY_LEN: usize = 1_000_000;

// The ordinary and borrowed paths share all index validation. The caller
// must have already checked the array length and every element's finiteness.
pub(super) fn array_index(a: &[f64], i: f64, id: &str) -> Result<Value, Diagnostic> {
    if !i.is_finite() {
        return Err(Diagnostic::new("NON_FINITE", id));
    }
    if i.fract() != 0.0 || i < 0.0 || i >= a.len() as f64 {
        return Err(Diagnostic::new("INDEX", id));
    }
    Ok(Value::Number(a[i as usize]))
}

/// Evaluate one node from its ordered data inputs, without performing any I/O.
pub(crate) fn eval(node: &Node, inputs: &[&Value]) -> Result<Value, Diagnostic> {
    use Value::{Array, Number, Text};

    let error = |code| Diagnostic::new(code, &node.id);
    let arity = match &node.op {
        Op::Periodic(_) | Op::TimingTap { .. } => return Err(error("TIME_SOURCE")),
        Op::Pipeline(_) | Op::StreamTap { .. } => return Err(error("SYNC_SOURCE")),
        Op::Acquire { .. } => return Err(error("DAQ")),
        Op::Constant(_) | Op::RngState { .. } | Op::EnumSelect { .. } | Op::BoolTensor { .. } => 0,
        Op::EnumCase { .. } => 1,
        Op::Power
        | Op::Sqrt
        | Op::Log
        | Op::Exp
        | Op::Sin
        | Op::Cos
        | Op::Tan
        | Op::RoundEven
        | Op::Ceil
        | Op::Floor
        | Op::InverseTrig { .. } => {
            return crate::arithmetic::math(&node.op, inputs).map_err(error);
        }
        Op::BoolNot
        | Op::Path { .. }
        | Op::Absolute
        | Op::Negate
        | Op::Reciprocal
        | Op::BitSet { .. }
        | Op::FixedPoint { .. }
        | Op::BoolAll
        | Op::BitNot
        | Op::TextCase { .. }
        | Op::TextTrim { .. }
        | Op::Cast { .. }
        | Op::Reshape { .. }
        | Op::NdIndex { .. }
        | Op::TensorShape
        | Op::TensorSort { .. }
        | Op::TensorRotate { .. }
        | Op::TensorUnique
        | Op::TensorFill { .. }
        | Op::TensorSlice { .. }
        | Op::TensorReverse { .. }
        | Op::TensorCount
        | Op::Transpose
        | Op::Length
        | Op::ByteLength
        | Op::ScalarCount
        | Op::Utf8Size
        | Op::MakeSet
        | Op::SetCount
        | Op::ToBytes
        | Op::FromBytes
        | Op::Utf8Encode
        | Op::Utf8Decode
        | Op::Case { .. }
        | Op::Display
        | Op::Size
        | Op::Sum => 1,
        Op::Timestamp { .. }
        | Op::MakeComplex
        | Op::SetContains
        | Op::BoolAnd
        | Op::BoolOr
        | Op::BoolXor
        | Op::BitAnd
        | Op::BitXor
        | Op::BitShift { .. }
        | Op::BitRotate { .. }
        | Op::Add
        | Op::Subtract
        | Op::Multiply
        | Op::Divide
        | Op::Equal
        | Op::NotEqual
        | Op::Less
        | Op::LessEqual
        | Op::Greater
        | Op::GreaterEqual
        | Op::Concat
        | Op::Index
        | Op::TensorReplace { .. }
        | Op::TensorInsert { .. }
        | Op::TensorConcat { .. }
        | Op::Append => 2,
        Op::InRange { .. }
        | Op::Clamp
        | Op::BitExtract
        | Op::Select
        | Op::TextSlice
        | Op::ByteSlice
        | Op::TextFind
        | Op::TensorStride
        | Op::TensorFind => 3,
        Op::TensorStack => return crate::tensor::stack::stack(inputs, &node.id),
        Op::ArrayTripCount { shortest } => {
            if inputs.len() < 2 {
                return Err(error("ARITY"));
            }
            // Array producers and state boundaries validate elements. Read
            // lengths only, even if several ports share a large array.
            let mut count = None;
            for input in inputs {
                let Array(a) = input else {
                    return Err(error("TYPE"));
                };
                if a.len() > MAX_ARRAY_LEN {
                    return Err(error("LIMIT"));
                }
                count = Some(match count {
                    None => a.len(),
                    Some(n) if *shortest => usize::min(n, a.len()),
                    Some(n) if n == a.len() => n,
                    Some(_) => return Err(error("ARRAY_LENGTH_MISMATCH")),
                });
            }
            // The caller can apply a separate loop limit after this check.
            return Ok(Number(count.unwrap_or_default() as f64));
        }
        Op::Array => {
            if inputs.len() > MAX_ARRAY_LEN {
                return Err(error("LIMIT"));
            }
            let mut values = Vec::with_capacity(inputs.len());
            for input in inputs {
                let Number(n) = input else {
                    return Err(error("TYPE"));
                };
                if !n.is_finite() {
                    return Err(error("NON_FINITE"));
                }
                values.push(*n);
            }
            return Ok(Array(values));
        }
        Op::Param { .. }
        | Op::Port { .. }
        | Op::SplitTimestamp { .. }
        | Op::SplitComplex
        | Op::RandomUniform
        | Op::DivRem { .. }
        | Op::TensorStackPadded
        | Op::TensorMask
        | Op::TextReplace
        | Op::TensorChannels { .. }
        | Op::TensorExtrema
        | Op::TensorDelete { .. }
        | Op::TensorSplit { .. }
        | Op::Call(_)
        | Op::ForLoop { .. }
        | Op::WhileLoop { .. }
        | Op::Collect { .. }
        | Op::Iterations
        | Op::History
        | Op::Branch { .. }
        | Op::TextBranch { .. }
        | Op::Sequence { .. } => return Err(error("TYPE")),
    };
    if inputs.len() != arity {
        return Err(error("ARITY"));
    }

    // The range operation must validate its endpoints before the value.
    if let (Op::InRange { .. } | Op::Clamp, [x, lo, hi]) = (&node.op, inputs) {
        return crate::arithmetic::range(&node.op, x, lo, hi).map_err(error);
    }

    // Complex components have independent non-finite semantics. Only this
    // operation delegates validation to make_complex; constants stay finite.
    if let (Op::MakeComplex, [real, imaginary]) = (&node.op, inputs) {
        return crate::make_complex(real, imaginary).map_err(error);
    }

    let comparison = matches!(
        node.op,
        Op::Equal | Op::NotEqual | Op::Greater | Op::GreaterEqual | Op::Less | Op::LessEqual
    );

    // These operations validate the shape and scalar arguments themselves.
    // Avoid rescanning the full tensor for sparse strides and early matches.
    if let (Op::TensorStride, [Value::Tensor(t), start, step]) = (&node.op, inputs) {
        return crate::tensor::sampling::stride(t, start, step, &node.id);
    }
    if let (Op::TensorFind, [Value::Tensor(t), needle, start]) = (&node.op, inputs) {
        return crate::tensor::ordering::find(t, needle, start, &node.id);
    }

    let check = |value: &Value| match value {
        // Numeric comparisons validate both typed operands after promoting
        // their declared types and handle NaN without admitting NaN literals.
        Number(_) | Value::Typed(_) if comparison => Ok(()),
        // Tensor elements were checked at creation or at the input boundary.
        // Select checks both shapes without rescanning the decimal payloads.
        Value::Tensor(t) if t.data.values.len() > MAX_ARRAY_LEN => Err(error("LIMIT")),
        Value::Tensor(_) if matches!(node.op, Op::NdIndex { .. }) => Ok(()),
        Value::Tensor(t)
            if matches!(
                node.op,
                Op::Select
                    | Op::TensorShape
                    | Op::TensorCount
                    | Op::MakeSet
                    | Op::ToBytes
                    | Op::BitSet { .. }
                    // Parse ordering keys once in the operation so its
                    // diagnostic can identify the first invalid element.
                    | Op::TensorSort { .. }
                    | Op::TensorUnique
                    | Op::TensorSlice { .. }
                    | Op::TensorInsert { .. }
                    | Op::TensorConcat { .. }
            ) =>
        {
            if tensor_size(&t.shape).map_err(error)? != t.data.values.len() as u64 {
                return Err(error("SHAPE"));
            }
            Ok(())
        }
        // Immutable sets are constructed in canonical order or validated
        // at the state boundary. Count and membership need no full scan.
        Value::Set { set } if set.values.len() > MAX_ARRAY_LEN => Err(error("LIMIT")),
        Value::Set { .. } if matches!(node.op, Op::SetCount | Op::SetContains | Op::Select) => {
            Ok(())
        }
        Value::Set { .. }
        | Value::BoolSet { .. }
        | Value::Typed(_)
        | Value::Vector(_)
        | Value::Tensor(_)
        | Value::Bytes { .. }
        | Value::Timestamp { .. }
        | Value::Path { .. }
        | Value::BitSet { .. }
        | Value::Fixed { .. }
        | Value::Complex { .. }
        | Value::RngState { .. }
        | Value::BoolTensor { .. }
        | Value::IndexOption { .. } => value.check_typed().map_err(error),
        Number(n) if !n.is_finite() => Err(error("NON_FINITE")),
        Array(a) if a.len() > MAX_ARRAY_LEN => Err(error("LIMIT")),
        Array(a) if a.iter().any(|n| !n.is_finite()) => Err(error("NON_FINITE")),
        Text(s) if s.len() > MAX_TEXT_BYTES => Err(error("LIMIT")),
        _ => Ok(()),
    };
    for input in inputs {
        check(input)?;
    }

    let value = match (&node.op, inputs) {
        (
            Op::EnumSelect {
                definition,
                selected,
            },
            [],
        ) => {
            return Ok(Value::Enum(onm_core::enumeration::EnumValue {
                type_id: definition.type_id.clone(),
                id: *selected,
            }));
        }
        (
            Op::EnumCase {
                type_id,
                arms,
                default,
            },
            [Value::Enum(v)],
        ) if *type_id == v.type_id => arms
            .get(&v.id)
            .or(default.as_ref())
            .ok_or_else(|| error("ENUM_MISSING"))?,
        (
            Op::RngState {
                method,
                version,
                state,
            },
            [],
        ) => {
            onm_core::check_rng_state(method, *version, state).map_err(error)?;
            return Ok(Value::RngState {
                method: method.clone(),
                version: *version,
                state: state.clone(),
            });
        }
        (Op::BoolTensor { shape, values }, []) => {
            onm_core::check_bool_tensor(shape, values).map_err(error)?;
            return Ok(Value::BoolTensor {
                shape: shape.clone(),
                values: values.clone(),
            });
        }
        (Op::BoolAll, [Value::BoolTensor { values, .. }]) => {
            return Ok(Value::Bool(values.iter().all(|&v| v)));
        }
        (Op::Timestamp { epoch }, [seconds, nanos]) => {
            return crate::waveform::timestamp(seconds, nanos, *epoch).map_err(error);
        }
        (Op::Path { style }, [Text(input)]) => {
            let absolute = style.is_absolute(input).map_err(error)?;
            return Ok(Value::Path {
                text: input.clone(),
                style: *style,
                absolute,
            });
        }
        (Op::Constant(value), []) => value,
        (Op::Display, [value]) => *value,
        (Op::Case { arms, default }, [Text(key)]) => arms.get(key).unwrap_or(default),
        (Op::Length, [Text(s)]) => return Ok(Number(s.chars().count() as f64)),
        (Op::ByteLength, [Text(s)]) => return Ok(Number(s.len() as f64)),
        (Op::ScalarCount, [Text(s)]) => return Ok(text::length(s.chars().count())),
        (Op::Utf8Size, [Text(s)]) => return Ok(text::length(s.len())),
        (Op::MakeSet, [input]) => return crate::sets::make(input).map_err(error),
        (Op::SetCount, [Value::Set { set }]) => return Ok(text::length(set.values.len())),
        (Op::SetCount, [Value::BoolSet { bool_set }]) => return Ok(text::length(bool_set.len())),
        (Op::SetContains, [set, needle]) => {
            return crate::sets::contains(set, needle).map_err(error);
        }
        (Op::ToBytes, [Value::Tensor(t)]) => return crate::tensor::to_bytes(t).map_err(error),
        (Op::FromBytes, [Value::Bytes { bytes }]) => return Ok(crate::tensor::from_bytes(bytes)),
        (Op::Utf8Encode, [Text(s)]) => {
            if s.len() > MAX_ARRAY_LEN {
                return Err(error("LIMIT"));
            }
            return Ok(Value::Vector(Vector {
                dtype: Kind::U8,
                values: s.as_bytes().iter().map(u8::to_string).collect(),
            }));
        }
        (Op::Utf8Decode, [Value::Vector(v)]) => return text::decode(v, &node.id),
        (Op::TextCase { direction }, [Text(s)]) => {
            return text::change_case(s, direction).map_err(error);
        }
        (Op::TextTrim { edge }, [Text(s)]) => {
            return Ok(Text(text::trim(s, edge).to_owned()));
        }
        (Op::TextFind, [Text(s), Text(needle), start]) => {
            return text::find(s, needle, start).map_err(error);
        }
        (Op::TextSlice, [Text(s), start, count]) => {
            return Ok(Text(
                text::text_slice(s, start, count).map_err(error)?.to_owned(),
            ));
        }
        (Op::ByteSlice, [Value::Vector(v), start, count]) => {
            return Ok(Value::Vector(Vector {
                dtype: Kind::U8,
                values: text::byte_slice(v, start, count).map_err(error)?.to_vec(),
            }));
        }
        (
            Op::TensorSort { .. } | Op::TensorRotate { .. } | Op::TensorUnique,
            [Value::Tensor(t)],
        ) => {
            return crate::tensor::ordering::apply(&node.op, t, &node.id);
        }
        (Op::TensorSlice { starts, counts }, [Value::Tensor(t)]) => {
            return crate::tensor::ranges::slice(t, starts, counts, &node.id);
        }
        (
            Op::TensorInsert { .. } | Op::TensorConcat { .. },
            [Value::Tensor(a), Value::Tensor(b)],
        ) => {
            return crate::tensor::ranges::join(&node.op, a, b, &node.id);
        }
        (Op::TensorFill { shape }, [value]) => {
            return crate::tensor::fill(shape, value, &node.id);
        }
        (Op::TensorReplace { indices }, [Value::Tensor(t), value]) => {
            return crate::tensor::replace(t, indices, value, &node.id);
        }
        (Op::TensorReverse { axis }, [Value::Tensor(t)]) => {
            return crate::tensor::reverse(t, axis, &node.id);
        }
        (Op::TensorShape, [Value::Tensor(t)]) => {
            if t.shape.len() > MAX_ARRAY_LEN {
                return Err(error("LIMIT"));
            }
            return Ok(Value::Vector(Vector {
                dtype: Kind::U64,
                values: t.shape.clone(),
            }));
        }
        (Op::TensorCount, [Value::Tensor(t)]) => {
            return Ok(text::length(t.data.values.len()));
        }
        (Op::Transpose, [Value::Tensor(t)]) => return crate::tensor::transpose(t, &node.id),
        (Op::Reshape { shape }, [Value::Vector(data) | Value::Tensor(Tensor { data, .. })]) => {
            return crate::tensor::reshape(shape, data, &node.id);
        }
        (Op::NdIndex { indices }, [Value::Tensor(t)]) => {
            return crate::tensor::index(t, indices, &node.id);
        }
        (Op::Size, [Array(a)]) => return Ok(Number(a.len() as f64)),
        (Op::Index, [Array(a), Number(i)]) => return array_index(a, *i, &node.id),
        (Op::Append, [Array(a), Number(n)]) => {
            if a.len() == MAX_ARRAY_LEN {
                return Err(error("LIMIT"));
            }
            let mut result = Vec::with_capacity(a.len() + 1);
            result.extend_from_slice(a);
            result.push(*n);
            return Ok(Array(result));
        }
        (Op::Sum, [Array(a)]) => &Number(a.iter().fold(0.0, |total, x| total + x)),
        (Op::Concat, [Text(a), Text(b)]) => {
            // Reject oversized results before allocating a combined buffer.
            if a.len() + b.len() > MAX_TEXT_BYTES {
                return Err(error("LIMIT"));
            }
            let mut result = String::with_capacity(a.len() + b.len());
            result.push_str(a);
            result.push_str(b);
            return Ok(Text(result));
        }
        (Op::Cast { dtype, rounding }, [v]) => {
            return dtype
                .convert(v.numeric().map_err(error)?, *rounding)
                .map_err(error);
        }
        // All data inputs have arrived and passed validation, even for
        // false AND and true OR. Numeric values are never truthy here.
        (Op::BoolAnd, [Value::Bool(a), Value::Bool(b)]) => return Ok(Value::Bool(*a & *b)),
        (Op::BoolOr, [Value::Bool(a), Value::Bool(b)]) => return Ok(Value::Bool(*a | *b)),
        (Op::BoolXor, [Value::Bool(a), Value::Bool(b)]) => return Ok(Value::Bool(*a ^ *b)),
        (Op::BoolNot, [Value::Bool(a)]) => return Ok(Value::Bool(!*a)),
        (Op::BitShift { .. } | Op::BitRotate { .. } | Op::BitExtract, _) => {
            return crate::arithmetic::bit_field(&node.op, inputs).map_err(error);
        }
        (Op::BitAnd | Op::BitXor | Op::BitNot, _) => {
            return crate::arithmetic::bitwise(&node.op, inputs).map_err(error);
        }
        (Op::Select, [Value::Bool(condition), yes, no]) => {
            return crate::arithmetic::select(*condition, yes, no).map_err(error);
        }
        (_, [a, b]) if comparison => {
            return crate::arithmetic::compare(&node.op, a, b).map_err(error);
        }
        (Op::BitSet { width }, [Value::Tensor(t)]) => {
            return crate::tensor::bit_set(*width, t).map_err(error);
        }
        (Op::FixedPoint { fraction_bits }, [x]) => {
            return crate::arithmetic::fixed_point(x, *fraction_bits).map_err(error);
        }
        (Op::Absolute | Op::Negate | Op::Reciprocal, [x]) => {
            return crate::arithmetic::unary(&node.op, x).map_err(error);
        }
        (Op::Add | Op::Multiply | Op::Subtract | Op::Divide, [a, b]) => {
            return crate::arithmetic::binary(&node.op, a, b).map_err(error);
        }
        (Op::Size, [Value::Vector(v)]) => return Ok(Number(v.values.len() as f64)),
        (Op::Index, [Value::Vector(v), Number(i)]) => {
            if *i < 0.0 || i.fract() != 0.0 {
                return Err(error("INDEX"));
            }
            let x = v.values.get(*i as usize).ok_or_else(|| error("INDEX"))?;
            return v
                .dtype
                .convert(v.dtype.parse(x).map_err(error)?, onm_core::Rounding::Exact)
                .map_err(error);
        }
        (Op::Append, [Value::Vector(v), x]) if x.ty() == v.dtype.scalar() => {
            if v.values.len() >= MAX_ARRAY_LEN {
                return Err(error("LIMIT"));
            }
            let mut out = v.clone();
            out.values.push(match x {
                Value::Typed(t) => t.value.clone(),
                Number(n) => n.to_string(),
                _ => return Err(error("TYPE")),
            });
            return Ok(Value::Vector(out));
        }
        (Op::Sum, [Value::Vector(v)]) => {
            let mut total = v
                .dtype
                .convert(onm_core::Numeric::Int(0), onm_core::Rounding::Exact)
                .map_err(error)?;
            for s in &v.values {
                let x = Value::Typed(onm_core::Scalar {
                    dtype: v.dtype,
                    value: s.clone(),
                });
                total = crate::arithmetic::binary(&Op::Add, &total, &x).map_err(error)?;
            }
            return Ok(total);
        }
        _ => return Err(error("TYPE")),
    };
    check(value)?;
    copy_value(value, &node.id)
}

// Typed f64 literals share Type::Number with native numbers. Normalize
// constants, case outputs and default arguments at their point of use.
pub(crate) fn copy_value(value: &Value, id: &str) -> Result<Value, Diagnostic> {
    if let Value::Typed(x) = value {
        let error = |code| Diagnostic::new(code, id);
        return x
            .dtype
            .convert(
                x.dtype.parse(&x.value).map_err(error)?,
                onm_core::Rounding::Exact,
            )
            .map_err(error);
    }
    Ok(value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Value::{Array, Bool, Number, Text};

    fn run(op: Op, inputs: &[&Value]) -> Result<Value, Diagnostic> {
        let node = Node {
            id: "op".into(),
            label: String::new(),
            op,
            inputs: vec![],
            after: vec![],
        };
        eval(&node, inputs)
    }

    fn failure(code: &'static str) -> Result<Value, Diagnostic> {
        Err(Diagnostic::new(code, "op"))
    }

    #[test]
    fn sets_compare_numeric_keys_and_reserve_sort_storage() {
        let input = Value::Tensor(Tensor {
            shape: vec!["5".into()],
            data: Vector {
                dtype: Kind::I64,
                values: ["-0", "+2", "10", "002", "-9"].map(String::from).to_vec(),
            },
        });
        let set = run(Op::MakeSet, &[&input]).unwrap();
        assert_eq!(
            set,
            Value::Set {
                set: Vector {
                    dtype: Kind::I64,
                    values: ["-9", "0", "2", "10"].map(String::from).to_vec()
                }
            }
        );
        assert!(crate::sets::allocation(&input) >= crate::size(&set) + 5 * size_of::<i128>());
        let two = Value::Typed(onm_core::Scalar {
            dtype: Kind::I64,
            value: "02".into(),
        });
        assert_eq!(run(Op::SetContains, &[&set, &two]), Ok(Bool(true)));
        assert_eq!(run(Op::SetContains, &[&set, &Number(2.)]), failure("TYPE"));
        let input = Value::BoolTensor {
            shape: vec!["3".into()],
            values: vec![true, false, true],
        };
        assert_eq!(
            run(Op::MakeSet, &[&input]),
            Ok(Value::BoolSet {
                bool_set: vec![false, true]
            })
        );
    }

    #[test]
    fn raw_octets_round_trip_without_text_conversion() {
        for bytes in [vec![], vec![0, 255, 0], (0..=u8::MAX).collect()] {
            let value = Value::Bytes { bytes };
            let tensor = run(Op::FromBytes, &[&value]).unwrap();
            let Value::Bytes { bytes } = &value else {
                unreachable!()
            };
            assert_eq!(
                crate::tensor::from_bytes_allocation(bytes),
                crate::size(&tensor)
            );
            assert_eq!(run(Op::ToBytes, &[&tensor]), Ok(value));
        }
        let malformed = Value::Tensor(Tensor {
            shape: vec!["1".into()],
            data: Vector {
                dtype: Kind::U8,
                values: vec!["256".into()],
            },
        });
        assert_eq!(run(Op::ToBytes, &[&malformed]), failure("NUM_RANGE"));
        let oversized = Value::Bytes {
            bytes: vec![0; MAX_ARRAY_LEN + 1],
        };
        assert_eq!(run(Op::FromBytes, &[&oversized]), failure("LIMIT"));
        assert_eq!(run(Op::FromBytes, &[&Text("abc".into())]), failure("TYPE"));
    }

    #[test]
    fn path_classification_depends_only_on_the_declared_style() {
        use onm_core::PathStyle::{Posix, Windows};
        let path = |style, input: &str| run(Op::Path { style }, &[&Text(input.into())]);
        assert_eq!(run(Op::Path { style: Posix }, &[]), failure("ARITY"));
        assert_eq!(
            run(Op::Path { style: Windows }, &[&Bool(false)]),
            failure("TYPE")
        );
        for (style, text, absolute) in [
            (Posix, "../data", false),
            (Posix, "/測定/../data", true),
            (Posix, r"C:\data", false),
            (Posix, r"\root", false),
            (Windows, r"C:\測定\..\data", true),
            (Windows, "z:/tmp", true),
            (Windows, r"C:..\data", false),
            (Windows, "C:", false),
            (Windows, r"\data", false),
            (Windows, "/data", false),
            (Windows, r"\\server\share", true),
            (Windows, "//server/share/../data", true),
            (Windows, r"\\server", false),
            (Windows, r"\\?\C:\tmp", true),
            (Windows, r"\\?\UNC\server\share", true),
        ] {
            assert_eq!(
                path(style, text),
                Ok(Value::Path {
                    text: text.into(),
                    style,
                    absolute
                })
            );
        }
        for style in [Posix, Windows] {
            for input in ["", "a\0b"] {
                assert_eq!(path(style, input), failure("PATH_INVALID"));
            }
        }
    }

    #[test]
    fn bit_set_checks_bounds_before_indexing_and_keeps_leading_zeroes() {
        let make = |width, positions: &[&str]| {
            let t = Value::Tensor(Tensor {
                shape: vec![positions.len().to_string()],
                data: Vector {
                    dtype: Kind::U32,
                    values: positions.iter().map(|s| s.to_string()).collect(),
                },
            });
            run(Op::BitSet { width }, &[&t])
        };
        assert_eq!(
            make(4, &["0", "2", "02"]),
            Ok(Value::BitSet {
                width: 4,
                bits: "0101".into()
            })
        );
        assert_eq!(
            make(4, &[]),
            Ok(Value::BitSet {
                width: 4,
                bits: "0000".into()
            })
        );
        assert_eq!(make(4, &["0", "4294967295"]), failure("BIT_RANGE"));
        assert_eq!(make(4, &["-1"]), failure("NUM_RANGE"));
        assert_eq!(make(0, &[]), failure("BIT_WIDTH"));
        assert_eq!(make(u32::MAX, &[]), failure("LIMIT"));
    }

    #[test]
    fn fixed_point_canonicalizes_raw_and_checks_both_select_inputs() {
        let fixed = |text: &str| {
            let x = Value::Typed(onm_core::Scalar {
                dtype: Kind::I8,
                value: text.into(),
            });
            run(Op::FixedPoint { fraction_bits: 2 }, &[&x])
        };
        let zero = fixed("-000").unwrap();
        assert_eq!(
            zero,
            Value::Fixed {
                dtype: Kind::I8,
                fraction_bits: 2,
                raw: "0".into(),
                decimal: "0".into()
            }
        );
        let valid = fixed("-005").unwrap();
        assert_eq!(
            valid,
            Value::Fixed {
                dtype: Kind::I8,
                fraction_bits: 2,
                raw: "-5".into(),
                decimal: "-1.25".into()
            }
        );
        assert_eq!(
            run(Op::Select, &[&Bool(true), &valid, &zero]),
            Ok(valid.clone())
        );
        let mut invalid = zero;
        if let Value::Fixed { decimal, .. } = &mut invalid {
            *decimal = "1".into();
        }
        assert_eq!(
            run(Op::Select, &[&Bool(true), &valid, &invalid]),
            failure("NUM_RANGE")
        );
    }

    #[test]
    fn make_complex_preserves_nan_without_relaxing_constant_validation() {
        for nan in [
            Number(f64::NAN),
            Value::Typed(onm_core::Scalar {
                dtype: Kind::F32,
                value: "NaN".into(),
            }),
        ] {
            let z = run(Op::MakeComplex, &[&Number(3.0), &nan]).unwrap();
            let (real, Number(imaginary)) = crate::split_complex(&z).unwrap() else {
                panic!("expected promoted f64 components");
            };
            assert_eq!(real, Number(3.0));
            assert!(imaginary.is_nan());
            assert_eq!(run(Op::Constant(nan), &[]), failure("NON_FINITE"));
        }
    }

    #[test]
    fn bit_fields_validate_counts_before_native_shifts() {
        use onm_core::BitDirection::Left;
        let u = |n: u64| {
            Value::Typed(onm_core::Scalar {
                dtype: Kind::U64,
                value: n.to_string(),
            })
        };
        let x = u(u64::MAX);
        assert_eq!(run(Op::BitExtract, &[&x, &u(0), &u(64)]), Ok(x.clone()));
        assert_eq!(run(Op::BitExtract, &[&x, &x, &x]), failure("BIT_RANGE"));
        assert_eq!(run(Op::BitExtract, &[&x, &u(1), &x]), failure("BIT_RANGE"));
        assert_eq!(
            run(Op::BitRotate { direction: Left }, &[&x, &u(64)]),
            Ok(x.clone())
        );
        assert_eq!(
            run(Op::BitShift { direction: Left }, &[&x, &x]),
            failure("BIT_RANGE")
        );
        assert_eq!(
            run(Op::BitShift { direction: Left }, &[&x, &Number(1.)]),
            failure("TYPE")
        );
        assert_eq!(run(Op::BitExtract, &[&x, &x]), failure("ARITY"));
    }

    #[test]
    fn bitwise_operators_reject_coercion_even_before_graph_validation() {
        let typed = |dtype, s: &str| {
            Value::Typed(onm_core::Scalar {
                dtype,
                value: s.into(),
            })
        };
        let one = typed(Kind::U8, "1");
        assert_eq!(run(Op::BitNot, &[&one]), Ok(typed(Kind::U8, "254")));
        assert_eq!(
            run(Op::BitNot, &[&typed(Kind::I8, "1")]),
            Ok(typed(Kind::I8, "-2"))
        );
        assert_eq!(
            run(Op::BitNot, &[&typed(Kind::U64, "0")]),
            Ok(typed(Kind::U64, "18446744073709551615"))
        );
        assert_eq!(run(Op::BoolNot, &[&one]), failure("TYPE"));
        assert_eq!(run(Op::BitNot, &[&Bool(true)]), failure("TYPE"));
        for op in [Op::BitAnd, Op::BitXor] {
            for incompatible in [typed(Kind::I8, "1"), typed(Kind::U16, "1"), Number(1.)] {
                assert_eq!(run(op.clone(), &[&one, &incompatible]), failure("TYPE"));
            }
        }
        assert_eq!(run(Op::BoolAnd, &[&Bool(false)]), failure("ARITY"));
        assert_eq!(run(Op::BoolOr, &[&Bool(true), &one]), failure("TYPE"));
    }

    #[test]
    fn math_checks_inputs_before_domains_and_rejects_implicit_promotion() {
        use onm_core::TrigFunction::{Acos, Asin, Atan};
        let f32_value = Value::Typed(onm_core::Scalar {
            dtype: Kind::F32,
            value: "1".into(),
        });
        for op in [
            Op::Sqrt,
            Op::Log,
            Op::Exp,
            Op::Sin,
            Op::Cos,
            Op::Tan,
            Op::RoundEven,
            Op::Ceil,
            Op::Floor,
            Op::InverseTrig { function: Asin },
            Op::InverseTrig { function: Acos },
            Op::InverseTrig { function: Atan },
        ] {
            assert_eq!(run(op.clone(), &[]), failure("ARITY"));
            assert_eq!(run(op.clone(), &[&f32_value]), failure("TYPE"));
            for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert_eq!(run(op.clone(), &[&Number(x)]), failure("NON_FINITE"));
            }
        }
        for op in [Op::Power, Op::Log] {
            assert_eq!(
                run(op.clone(), &[&Number(f64::NAN), &Number(0.0)]),
                failure("NON_FINITE")
            );
            assert_eq!(
                run(op, &[&Number(-1.0), &Number(f64::INFINITY)]),
                failure("NON_FINITE")
            );
        }
    }

    #[test]
    fn rounding_preserves_zero_signs_and_large_integers() {
        let rounded = |op, x| {
            let Number(y) = run(op, &[&Number(x)]).unwrap() else {
                panic!("expected f64");
            };
            y.to_bits()
        };
        for op in [Op::RoundEven, Op::Ceil, Op::Floor] {
            for x in [0.0, -0.0, f64::MAX, f64::MIN] {
                assert_eq!(rounded(op.clone(), x), x.to_bits());
            }
        }
        assert_eq!(rounded(Op::RoundEven, -0.5), (-0.0_f64).to_bits());
        assert_eq!(rounded(Op::Ceil, -0.25), (-0.0_f64).to_bits());
        assert_eq!(rounded(Op::Floor, 0.25), 0.0_f64.to_bits());
    }

    #[test]
    fn unary_rejects_non_finite_inputs_before_computing_reciprocals() {
        for op in [Op::Negate, Op::Absolute, Op::Reciprocal] {
            for input in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert_eq!(run(op.clone(), &[&Number(input)]), failure("NON_FINITE"));
            }
            assert_eq!(run(op.clone(), &[]), failure("ARITY"));
            assert_eq!(run(op, &[&Bool(true)]), failure("TYPE"));
        }
    }

    #[test]
    fn arithmetic_uses_ordered_operands() {
        let args = [&Number(7.0), &Number(2.0)];
        assert_eq!(run(Op::Add, &args), Ok(Number(9.0)));
        assert_eq!(run(Op::Subtract, &args), Ok(Number(5.0)));
        assert_eq!(run(Op::Multiply, &args), Ok(Number(14.0)));
        assert_eq!(run(Op::Divide, &args), Ok(Number(3.5)));
        assert_eq!(run(Op::Greater, &args), Ok(Bool(true)));
        assert_eq!(run(Op::Greater, &[args[0], args[0]]), Ok(Bool(false)));
    }

    #[test]
    fn comparisons_treat_nan_as_unordered_and_literals_remain_finite_only() {
        let x = Number(1.0);
        for nan in [
            Number(f64::NAN),
            Value::Typed(onm_core::Scalar {
                dtype: Kind::F32,
                value: "NaN".into(),
            }),
            Value::Typed(onm_core::Scalar {
                dtype: Kind::F64,
                value: "-NaN".into(),
            }),
        ] {
            for op in [
                Op::Equal,
                Op::NotEqual,
                Op::Greater,
                Op::GreaterEqual,
                Op::Less,
                Op::LessEqual,
            ] {
                for inputs in [[&nan, &x], [&x, &nan], [&nan, &nan]] {
                    assert_eq!(
                        run(op.clone(), &inputs),
                        Ok(Bool(matches!(op, Op::NotEqual)))
                    );
                }
                assert_eq!(run(op.clone(), &[&nan, &Bool(false)]), failure("TYPE"));
                assert_eq!(
                    run(op, &[&x, &Number(f64::INFINITY)]),
                    failure("NON_FINITE")
                );
            }
            assert_eq!(run(Op::Add, &[&x, &nan]), failure("NON_FINITE"));
            assert_eq!(run(Op::Constant(nan), &[]), failure("NON_FINITE"));
        }
    }

    #[test]
    fn invalid_bounds_take_precedence_over_the_value() {
        let inside = Op::InRange {
            include_lower: true,
            include_upper: true,
        };
        let (lo, hi) = (Number(0.), Number(2.));
        for nan in [
            Number(f64::NAN),
            Value::Typed(onm_core::Scalar {
                dtype: Kind::F32,
                value: "NaN".into(),
            }),
            Value::Typed(onm_core::Scalar {
                dtype: Kind::F64,
                value: "-NaN".into(),
            }),
        ] {
            for op in [inside.clone(), Op::Clamp] {
                for args in [
                    [&lo, &nan, &hi],
                    [&lo, &lo, &nan],
                    [&nan, &hi, &lo],
                    [&nan, &nan, &nan],
                ] {
                    assert_eq!(run(op.clone(), &args), failure("INVALID_BOUNDS"));
                }
            }
            assert_eq!(run(inside.clone(), &[&nan, &lo, &hi]), Ok(Bool(false)));
            assert_eq!(run(Op::Clamp, &[&nan, &lo, &hi]), failure("NON_FINITE"));
            assert_eq!(
                run(Op::Select, &[&Bool(true), &lo, &nan]),
                failure("NON_FINITE")
            );
            assert_eq!(
                run(Op::Select, &[&Bool(false), &nan, &lo]),
                failure("NON_FINITE")
            );
        }
        let invalid = Value::Typed(onm_core::Scalar {
            dtype: Kind::I8,
            value: "999".into(),
        });
        assert_eq!(
            run(inside, &[&invalid, &hi, &lo]),
            failure("INVALID_BOUNDS")
        );
        assert_eq!(
            run(Op::Select, &[&Bool(false), &invalid, &lo]),
            failure("NUM_RANGE")
        );
    }

    #[test]
    fn equality_compares_optional_indices_as_checked_numbers() {
        let index = |s: Option<&str>| Value::IndexOption {
            index: s.map(str::to_owned),
        };
        let a = index(Some("0001"));
        let b = index(Some("1"));
        let none = index(None);
        assert_eq!(run(Op::Equal, &[&a, &b]), Ok(Bool(true)));
        assert_eq!(run(Op::NotEqual, &[&none, &a]), Ok(Bool(true)));
        assert_eq!(run(Op::Less, &[&none, &b]), failure("TYPE"));
        assert_eq!(
            run(Op::NotEqual, &[&none, &index(Some("-1"))]),
            failure("INDEX")
        );
        let bad = Value::Typed(onm_core::Scalar {
            dtype: Kind::I8,
            value: "NaN".into(),
        });
        assert_eq!(run(Op::NotEqual, &[&bad, &bad]), failure("NUM_RANGE"));
    }

    #[test]
    fn rejects_non_finite_values_and_both_zero_signs() {
        for zero in [0.0, -0.0] {
            assert_eq!(
                run(Op::Divide, &[&Number(1.0), &Number(zero)]),
                failure("DIV_ZERO")
            );
        }
        let max = Number(f64::MAX);
        assert_eq!(
            run(Op::Subtract, &[&max, &Number(-f64::MAX)]),
            failure("NON_FINITE")
        );
        assert_eq!(run(Op::Add, &[&max, &max]), failure("NON_FINITE"));
        assert_eq!(run(Op::Multiply, &[&max, &max]), failure("NON_FINITE"));
        assert_eq!(
            run(Op::Divide, &[&max, &Number(0.5)]),
            failure("NON_FINITE")
        );
        assert_eq!(
            run(Op::Add, &[&Number(f64::NAN), &max]),
            failure("NON_FINITE")
        );
        assert_eq!(
            run(Op::Constant(Number(f64::INFINITY)), &[]),
            failure("NON_FINITE")
        );
    }

    #[test]
    fn arrays_preserve_order_and_append_leaves_source_unchanged() {
        let empty = run(Op::Array, &[]).unwrap();
        assert_eq!(empty, Array(vec![]));
        assert_eq!(run(Op::Size, &[&empty]), Ok(Number(0.0)));
        assert_eq!(run(Op::Sum, &[&empty]), Ok(Number(0.0)));
        assert_eq!(run(Op::Index, &[&empty, &Number(0.0)]), failure("INDEX"));
        let source = run(Op::Array, &[&Number(2.5), &Number(-1.0)]).unwrap();
        let result = run(Op::Append, &[&source, &Number(8.0)]).unwrap();
        assert_eq!(source, Array(vec![2.5, -1.0]));
        assert_eq!(result, Array(vec![2.5, -1.0, 8.0]));
        assert_eq!(run(Op::Size, &[&result]), Ok(Number(3.0)));
        assert_eq!(run(Op::Index, &[&result, &Number(0.0)]), Ok(Number(2.5)));
        assert_eq!(run(Op::Index, &[&result, &Number(2.0)]), Ok(Number(8.0)));
        assert_eq!(run(Op::Sum, &[&result]), Ok(Number(9.5)));
        for i in [-1.0, 0.5, 3.0, f64::MAX] {
            assert_eq!(run(Op::Index, &[&result, &Number(i)]), failure("INDEX"));
        }
    }

    #[test]
    fn array_size_limits_apply_before_building_or_extending() {
        let full = Array(vec![0.0; MAX_ARRAY_LEN]);
        assert_eq!(run(Op::Size, &[&full]), Ok(Number(MAX_ARRAY_LEN as f64)));
        assert_eq!(run(Op::Append, &[&full, &Number(0.0)]), failure("LIMIT"));
        let oversized = Array(vec![0.0; MAX_ARRAY_LEN + 1]);
        assert_eq!(run(Op::Constant(oversized), &[]), failure("LIMIT"));
        let zero = Number(0.0);
        assert_eq!(
            run(Op::Array, &vec![&zero; MAX_ARRAY_LEN + 1]),
            failure("LIMIT")
        );
    }

    #[test]
    fn arrays_reject_non_finite_inputs_and_overflow() {
        assert_eq!(run(Op::Array, &[&Number(f64::NAN)]), failure("NON_FINITE"));
        let bad = Array(vec![1.0, f64::INFINITY]);
        assert_eq!(run(Op::Index, &[&bad, &Number(0.0)]), failure("NON_FINITE"));
        assert_eq!(run(Op::Constant(bad), &[]), failure("NON_FINITE"));
        let huge = Array(vec![f64::MAX, f64::MAX]);
        assert_eq!(run(Op::Sum, &[&huge]), failure("NON_FINITE"));
        assert_eq!(
            run(Op::Index, &[&huge, &Number(f64::NAN)]),
            failure("NON_FINITE")
        );
        assert_eq!(
            run(Op::Append, &[&huge, &Number(f64::NEG_INFINITY)]),
            failure("NON_FINITE")
        );
    }

    #[test]
    fn unicode_lengths_count_scalars_or_utf8_bytes() {
        let a = Text("e\u{301}".into());
        let b = Text("😀".into());
        let joined = run(Op::Concat, &[&a, &b]).unwrap();
        assert_eq!(joined, Text("e\u{301}😀".into()));
        assert_eq!(run(Op::Length, &[&joined]), Ok(Number(3.0)));
        assert_eq!(run(Op::ByteLength, &[&joined]), Ok(Number(7.0)));
        assert_eq!(run(Op::Length, &[&Text(String::new())]), Ok(Number(0.0)));
    }

    #[test]
    fn limits_utf8_bytes_including_concatenated_results() {
        let at_limit = Text("a".repeat(MAX_TEXT_BYTES));
        assert_eq!(
            run(Op::ByteLength, &[&at_limit]),
            Ok(Number(MAX_TEXT_BYTES as f64))
        );
        assert_eq!(
            run(Op::Concat, &[&at_limit, &Text("b".into())]),
            failure("LIMIT")
        );
        assert_eq!(
            run(Op::Constant(Text("a".repeat(MAX_TEXT_BYTES + 1))), &[]),
            failure("LIMIT")
        );
    }

    #[test]
    fn case_uses_exact_keys_and_default() {
        let case = Op::Case {
            arms: [("é".into(), Bool(true))].into(),
            default: Bool(false),
        };
        assert_eq!(run(case.clone(), &[&Text("é".into())]), Ok(Bool(true)));
        assert_eq!(run(case, &[&Text("e\u{301}".into())]), Ok(Bool(false)));
    }

    #[test]
    fn constants_and_display_preserve_types() {
        for v in [Number(-2.5), Text("値".into()), Bool(false)] {
            let output = run(Op::Constant(v.clone()), &[]).unwrap();
            assert_eq!(run(Op::Display, &[&output]), Ok(v));
        }
    }

    #[test]
    fn malformed_inputs_have_node_specific_diagnostics() {
        assert_eq!(run(Op::Array, &[&Bool(true)]), failure("TYPE"));
        assert_eq!(run(Op::Size, &[&Number(3.0)]), failure("TYPE"));
        assert_eq!(run(Op::Sum, &[]), failure("ARITY"));
        assert_eq!(run(Op::Index, &[&Array(vec![])]), failure("ARITY"));
        assert_eq!(
            run(Op::Append, &[&Array(vec![]), &Bool(true)]),
            failure("TYPE")
        );
        assert_eq!(run(Op::History, &[]), failure("TYPE"));
        assert_eq!(run(Op::Display, &[]), failure("ARITY"));
        assert_eq!(
            run(Op::Constant(Bool(true)), &[&Bool(false)]),
            failure("ARITY")
        );
        assert_eq!(run(Op::Add, &[&Number(1.0)]), failure("ARITY"));
        assert_eq!(run(Op::Length, &[&Bool(true)]), failure("TYPE"));
        assert_eq!(
            run(Op::Divide, &[&Bool(true), &Number(0.0)]),
            failure("TYPE")
        );
        assert_eq!(
            run(Op::Concat, &[&Text("a".into()), &Number(1.0)]),
            failure("TYPE")
        );
    }
}

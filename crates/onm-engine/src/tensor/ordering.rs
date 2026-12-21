//! Rank-one numeric operations. Parse each ordering key once and carry
//! the original position so equal values retain their spelling and order.
use onm_core::{
    Diagnostic, Kind, MAX_INDEX_PORT, MIN_INDEX_PORT, MIN_PORT, Numeric, Op, Rounding, SortOrder,
    Tensor, Value, Vector, tensor_index, tensor_size,
};
use std::cmp::Reverse;
use std::collections::BTreeMap;

type Entry = (u64, usize);
const SIGN: u64 = 1 << 63;
// Outside the finite float key range. Integer keys can use all 64 bits.
const NAN_KEY: u64 = u64::MAX;

pub(crate) fn scratch(t: &Tensor) -> usize {
    size_of::<Entry>() * t.data.values.len()
}

// All entries of a single tensor have one dtype. Kind::parse checks the
// integer bounds and performs f32 rounding before we derive the key.
fn numeric_key(dtype: Kind, n: Numeric) -> u64 {
    match n {
        Numeric::Int(n) => {
            // Only u64 can exceed i64::MAX. Bias signed values into u64 order.
            if dtype == Kind::U64 {
                n as u64
            } else {
                (n as u64) ^ SIGN
            }
        }
        Numeric::Float(x) => {
            // IEEE magnitudes are reversed for negatives. Treat the two
            // zeros as equal while leaving their source strings untouched.
            let bits = if x == 0.0 { 0 } else { x.to_bits() };
            if x < 0.0 { !bits } else { bits | SIGN }
        }
    }
}

fn key(dtype: Kind, text: &str, allow_nan: bool) -> Result<u64, &'static str> {
    match dtype.parse(text) {
        Ok(n) => Ok(numeric_key(dtype, n)),
        Err("NON_FINITE") if allow_nan && text.parse::<f64>().is_ok_and(f64::is_nan) => Ok(NAN_KEY),
        Err(code) => Err(code),
    }
}

/// ARR-012 uses stored equality, including f32 rounding and equal signed
/// zeros. A NaN never matches, even if its spelling equals the search value.
pub(crate) fn find(
    t: &Tensor,
    needle: &Value,
    start: &Value,
    id: &str,
) -> Result<Value, Diagnostic> {
    let error = |code| Diagnostic::new(code, id);
    let dtype = t.data.dtype;
    if t.shape.len() != 1 || needle.ty() != dtype.scalar() || start.ty() != Kind::I64.scalar() {
        return Err(error("TYPE"));
    }
    if tensor_size(&t.shape).map_err(error)? != t.data.values.len() as u64 {
        return Err(error("SHAPE"));
    }
    if t.data.values.len() > super::MAX_ARRAY_LEN {
        return Err(error("LIMIT"));
    }
    let Numeric::Int(from) = start.numeric().map_err(error)? else {
        return Err(error("TYPE"));
    };
    let from = usize::try_from(from)
        .ok()
        .filter(|&pos| pos <= t.data.values.len())
        .ok_or_else(|| Diagnostic::new("INDEX", &format!("{id} axis=0")))?;
    let target = match needle {
        Value::Typed(x) => key(dtype, &x.value, true).map_err(error)?,
        Value::Number(x) if x.is_nan() => NAN_KEY,
        _ => numeric_key(dtype, needle.numeric().map_err(error)?),
    };
    if !matches!(dtype, Kind::F32 | Kind::F64) || target != NAN_KEY {
        for (i, value) in t.data.values.iter().enumerate().skip(from) {
            let candidate = key(dtype, value, true)
                .map_err(|code| Diagnostic::new(code, &format!("{id} index={i}")))?;
            if candidate == target {
                return Ok(Value::IndexOption {
                    index: Some(i.to_string()),
                });
            }
        }
    }
    Ok(Value::IndexOption { index: None })
}

pub(crate) fn extrema_allocation(t: &Tensor) -> usize {
    if t.data.values.is_empty() {
        return 0;
    }
    // Bound both canonical scalar strings, two u64 indices, and port names.
    // f64 is stored directly. Tiny f32 values may expand to fixed decimal.
    let scalar = match t.data.dtype {
        Kind::F64 => 0,
        Kind::F32 => 64,
        _ => 20,
    };
    2 * scalar + 2 * 20 + MAX_INDEX_PORT.len() + MIN_PORT.len() + MIN_INDEX_PORT.len()
}

/// One pass with constant workspace. Strict comparisons keep the first
/// occurrence of each extremum, including the original sign of a tied zero.
pub(crate) fn extrema(
    t: &Tensor,
    id: &str,
) -> Result<(Value, BTreeMap<String, Value>), Diagnostic> {
    let error = |code| Diagnostic::new(code, id);
    if t.shape.len() != 1 {
        return Err(error("TYPE"));
    }
    if tensor_size(&t.shape).map_err(error)? != t.data.values.len() as u64 {
        return Err(error("SHAPE"));
    }
    if t.data.values.len() > super::MAX_ARRAY_LEN {
        return Err(error("LIMIT"));
    }
    let dtype = t.data.dtype;
    let mut items = t.data.values.iter().enumerate().map(|(index, value)| {
        dtype
            .parse(value)
            .map(|n| (numeric_key(dtype, n), index, n))
            .map_err(|code| Diagnostic::new(code, &format!("{id} index={index}")))
    });
    let mut max = items.next().ok_or_else(|| error("EMPTY_EXTREMA"))??;
    let mut min = max;
    for item in items {
        let current = item?;
        if current.0 > max.0 {
            max = current;
        } else if current.0 < min.0 {
            min = current;
        }
    }
    let scalar = |n| dtype.convert(n, Rounding::Exact).map_err(error);
    Ok((
        scalar(max.2)?,
        BTreeMap::from([
            (MAX_INDEX_PORT.to_owned(), crate::text::length(max.1)),
            (MIN_PORT.to_owned(), scalar(min.2)?),
            (MIN_INDEX_PORT.to_owned(), crate::text::length(min.1)),
        ]),
    ))
}

pub(crate) fn apply(op: &Op, t: &Tensor, id: &str) -> Result<Value, Diagnostic> {
    if t.shape.len() != 1 {
        return Err(Diagnostic::new("TYPE", id));
    }
    let input = &t.data.values;
    if let Op::TensorRotate { shift } = op {
        let shift = tensor_index(shift).map_err(|code| Diagnostic::new(code, id))?;
        let mut out = t.clone();
        if !input.is_empty() {
            let right = shift.rem_euclid(input.len() as i64) as usize;
            out.data.values.rotate_right(right);
        }
        return Ok(Value::Tensor(out));
    }
    let dtype = t.data.dtype;
    let unique = matches!(op, Op::TensorUnique);
    let mut entries: Vec<Entry> = Vec::with_capacity(input.len());
    for (i, text) in input.iter().enumerate() {
        let k = key(dtype, text, unique)
            .map_err(|code| Diagnostic::new(code, &format!("{id} index={i}")))?;
        entries.push((k, i));
    }

    // In-place sorting with the original position as the final tie-breaker
    // gives stable results in both directions without another payload copy.
    match op {
        Op::TensorSort {
            order: SortOrder::Descending,
        } => {
            entries.sort_unstable_by_key(|&(k, i)| (Reverse(k), i));
        }
        Op::TensorSort {
            order: SortOrder::Ascending,
        } => entries.sort_unstable(),
        Op::TensorUnique => {
            entries.sort_unstable();
            let float = matches!(dtype, Kind::F32 | Kind::F64);
            entries.dedup_by(|a, b| a.0 == b.0 && !(float && a.0 == NAN_KEY));
            // Keep the first spelling of each value, then restore input order.
            entries.sort_unstable_by_key(|&(_, i)| i);
        }
        _ => return Err(Diagnostic::new("TYPE", id)),
    }
    let shape = if unique {
        vec![entries.len().to_string()]
    } else {
        t.shape.clone()
    };
    let values = entries.iter().map(|&(_, i)| input[i].clone()).collect();
    Ok(Value::Tensor(Tensor {
        shape,
        data: Vector { dtype, values },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use onm_core::Node;

    fn run(op: Op, dtype: Kind, values: &[&str]) -> Result<Value, Diagnostic> {
        let node = Node {
            id: "rank".into(),
            label: String::new(),
            op,
            inputs: vec![],
            after: vec![],
        };
        let tensor = Value::Tensor(Tensor {
            shape: vec![values.len().to_string()],
            data: Vector {
                dtype,
                values: values.iter().map(|s| s.to_string()).collect(),
            },
        });
        crate::eval::eval(&node, &[&tensor])
    }

    #[test]
    fn extrema_reservation_covers_expanded_decimal_strings() {
        let t = Tensor {
            shape: vec!["2".into()],
            data: Vector {
                dtype: Kind::F32,
                values: vec!["1e-45".into(), "-1e-45".into()],
            },
        };
        let (max, ports) = extrema(&t, "rank").unwrap();
        let total = crate::size(&max)
            + ports
                .iter()
                .map(|(id, value)| id.len() + crate::size(value))
                .sum::<usize>();
        assert!(total <= extrema_allocation(&t));
    }

    #[test]
    fn search_skips_nan_and_matches_a_later_signed_zero() {
        let t = Tensor {
            shape: vec!["2".into()],
            data: Vector {
                dtype: Kind::F64,
                values: vec!["NaN".into(), "-0".into()],
            },
        };
        let start = Value::Typed(onm_core::Scalar {
            dtype: Kind::I64,
            value: "0".into(),
        });
        assert_eq!(
            find(&t, &Value::Number(f64::NAN), &start, "find"),
            Ok(Value::IndexOption { index: None })
        );
        assert_eq!(
            find(&t, &Value::Number(0.), &start, "find"),
            Ok(Value::IndexOption {
                index: Some("1".into())
            })
        );
    }

    #[test]
    fn extrema_reports_first_nan_before_publishing_any_port() {
        for dtype in [Kind::F32, Kind::F64] {
            let t = Tensor {
                shape: vec!["4".into()],
                data: Vector {
                    dtype,
                    values: ["3", "NaN", "4", "-NaN"]
                        .into_iter()
                        .map(String::from)
                        .collect(),
                },
            };
            assert_eq!(
                extrema(&t, "rank").unwrap_err(),
                Diagnostic::new("NON_FINITE", "rank index=1")
            );
        }
    }

    #[test]
    fn sort_reports_first_nan_and_unique_keeps_every_nan_in_place() {
        // NaN can only be injected in-memory. Project literals remain finite.
        let values = ["-0", "NaN", "1.0", "+0", "-NaN", "1"];
        for dtype in [Kind::F32, Kind::F64] {
            for order in [SortOrder::Ascending, SortOrder::Descending] {
                assert_eq!(
                    run(Op::TensorSort { order }, dtype, &values),
                    Err(Diagnostic::new("NON_FINITE", "rank index=1"))
                );
            }
            let Value::Tensor(out) = run(Op::TensorUnique, dtype, &values).unwrap() else {
                unreachable!()
            };
            assert_eq!(out.shape, ["4"]);
            assert_eq!(out.data.values, ["-0", "NaN", "1.0", "-NaN"]);
            assert_eq!(
                run(Op::TensorUnique, dtype, &["inf"]),
                Err(Diagnostic::new("NON_FINITE", "rank index=0"))
            );
        }
    }
}

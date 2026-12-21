//! Rank-one numeric operations. Parse each ordering key once and carry
//! the original position so equal values retain their spelling and order.
use onm_core::{Diagnostic, Kind, Numeric, Op, SortOrder, Tensor, Value, Vector, tensor_index};
use std::cmp::Reverse;

type Entry = (u64, usize);
const SIGN: u64 = 1 << 63;
// Outside the finite float key range. Integer keys can use all 64 bits.
const NAN_KEY: u64 = u64::MAX;

pub(crate) fn scratch(t: &Tensor) -> usize {
    size_of::<Entry>() * t.data.values.len()
}

// All entries of a single tensor have one dtype. Kind::parse checks the
// integer bounds and performs f32 rounding before we derive the key.
fn key(dtype: Kind, text: &str, unique: bool) -> Result<u64, &'static str> {
    match dtype.parse(text) {
        Ok(Numeric::Int(n)) => {
            // Only u64 can exceed i64::MAX. Bias signed values into u64 order.
            Ok(if dtype == Kind::U64 {
                n as u64
            } else {
                (n as u64) ^ SIGN
            })
        }
        Ok(Numeric::Float(x)) => {
            // IEEE magnitudes are reversed for negatives. Treat the two
            // zeros as equal while leaving their source strings untouched.
            let bits = if x == 0.0 { 0 } else { x.to_bits() };
            Ok(if x < 0.0 { !bits } else { bits | SIGN })
        }
        Err("NON_FINITE") if unique && text.parse::<f64>().is_ok_and(f64::is_nan) => Ok(NAN_KEY),
        Err(code) => Err(code),
    }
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

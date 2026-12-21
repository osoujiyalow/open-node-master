//! ARR-004. Validate the entire stack before allocating either output.
use super::{BYTE_BUDGET, MAX_ARRAY_LEN, Selection, scalar, strings_size};
use onm_core::{Diagnostic, Kind, Tensor, VALID_PORT, Value, Vector, tensor_length, tensor_size};

fn input_error(code: &'static str, id: &str, i: usize) -> Diagnostic {
    Diagnostic::new(code, &format!("{id} input={i}"))
}

fn shape_bytes(n: u64) -> usize {
    size_of::<String>() + 1 + n.checked_ilog10().unwrap_or(0) as usize
}

struct Plan {
    dtype: Kind,
    len: usize,
    bytes: usize,
}

// Inputs have already been checked for rank and well-formed dimensions.
// Iterate one axis at a time to avoid allocating rank-sized scratch space
// before the frame budget is charged.
fn dimensions<'a>(inputs: &'a [&'a Value], rank: usize) -> impl Iterator<Item = u64> + 'a {
    (0..rank).map(move |axis| {
        inputs
            .iter()
            .map(|v| {
                let Value::Tensor(t) = v else { unreachable!() };
                tensor_length(&t.shape[axis]).expect("validated axis")
            })
            .max()
            .unwrap_or(0)
    })
}

// Bound shape work separately from output storage. Each wire counts even
// when it references the same empty tensor. Check lengths before parsing
// decimal text so leading zeroes cannot turn a short stack into a huge scan.
fn check_shape_work(inputs: &[&Value], id: &str) -> Result<(), Diagnostic> {
    let limit = || Diagnostic::new("LIMIT", id);
    let mut remaining = BYTE_BUDGET;
    for input in inputs {
        if let Value::Tensor(t) = input {
            remaining = remaining
                .checked_sub(std::mem::size_of_val(t.shape.as_slice()))
                .ok_or_else(limit)?;
            for axis in &t.shape {
                remaining = remaining.checked_sub(axis.len()).ok_or_else(limit)?;
            }
        }
    }
    Ok(())
}

fn plan(args: &[&Value], padded: bool, id: &str) -> Result<Plan, Diagnostic> {
    let offset = usize::from(padded);
    let Some(first) = args.get(offset) else {
        return Err(Diagnostic::new("ARITY", id));
    };
    let inputs = &args[offset..];
    let limit = || Diagnostic::new("LIMIT", id);
    let fill = if padded {
        Some(scalar(args[0]).map_err(|code| input_error(code, id, 0))?)
    } else {
        None
    };
    let (dtype, rank) = match first {
        Value::Tensor(t) => (t.data.dtype, t.shape.len()),
        _ if padded => return Err(input_error("TYPE", id, offset)),
        _ => (
            first
                .ty()
                .numeric()
                .map_err(|code| input_error(code, id, 0))?,
            0,
        ),
    };
    check_shape_work(inputs, id)?;
    let mut previous = None;
    let mut original = 0usize;
    let mut bytes = 0usize;
    for (i, &item) in inputs.iter().enumerate() {
        let error = |code| input_error(code, id, i + offset);
        match (first, item) {
            (Value::Tensor(_), Value::Tensor(t)) => {
                if t.shape.len() != rank
                    || t.data.dtype != dtype
                    || fill.as_ref().is_some_and(|(k, _)| *k != dtype)
                {
                    return Err(error("TYPE"));
                }
                if tensor_size(&t.shape) != Ok(t.data.values.len() as u64) {
                    return Err(error("SHAPE"));
                }
                // Compare adjacent shapes so a long first spelling is
                // parsed at most twice for equality across all inputs.
                if !padded
                    && previous.is_some_and(|prev: &[String]| {
                        prev.iter()
                            .zip(&t.shape)
                            .any(|(a, b)| tensor_length(a) != tensor_length(b))
                    })
                {
                    return Err(error("SHAPE"));
                }
                previous = Some(t.shape.as_slice());
                original = original.saturating_add(t.data.values.len());
                if original > MAX_ARRAY_LEN {
                    return Err(limit());
                }
                bytes = bytes.saturating_add(strings_size(&t.data.values));
            }
            (Value::Tensor(_), _) | (_, Value::Tensor(_)) => return Err(error("TYPE")),
            _ => {
                let (k, text) = scalar(item).map_err(error)?;
                if k != dtype {
                    return Err(error("TYPE"));
                }
                original += 1;
                bytes = bytes.saturating_add(size_of::<String>() + text.len());
            }
        }
    }
    let mut len = Some(inputs.len() as u64);
    let mut shape = shape_bytes(inputs.len() as u64);
    for width in dimensions(inputs, rank) {
        // A later zero axis makes the total zero even after huge extents.
        len = if width == 0 {
            Some(0)
        } else {
            len.and_then(|n| n.checked_mul(width))
        };
        shape = shape.saturating_add(shape_bytes(width));
    }
    let len = len.ok_or_else(|| Diagnostic::new("SHAPE", id))?;
    if len > MAX_ARRAY_LEN as u64 {
        return Err(limit());
    }
    let len = len as usize;
    bytes = bytes.saturating_add(shape);
    if let Some((_, text)) = fill {
        bytes = bytes
            .saturating_add((len - original).saturating_mul(size_of::<String>() + text.len()))
            .saturating_add(shape)
            .saturating_add(len + VALID_PORT.len());
    }
    if bytes > BYTE_BUDGET {
        return Err(limit());
    }
    Ok(Plan { dtype, len, bytes })
}

pub(crate) fn allocation(args: &[&Value], padded: bool) -> usize {
    match plan(args, padded, "") {
        Ok(p) => p.bytes,
        Err(e) if e.code == "LIMIT" => BYTE_BUDGET + 1,
        Err(_) => 0,
    }
}

fn output_shape(inputs: &[&Value]) -> Vec<String> {
    let rank = match inputs[0] {
        Value::Tensor(t) => t.shape.len(),
        _ => 0,
    };
    let mut shape = Vec::with_capacity(rank + 1);
    shape.push(inputs.len().to_string());
    shape.extend(dimensions(inputs, rank).map(|width| width.to_string()));
    shape
}

pub(crate) fn stack(args: &[&Value], id: &str) -> Result<Value, Diagnostic> {
    let p = plan(args, false, id)?;
    let mut values = Vec::with_capacity(p.len);
    for item in args {
        if let Value::Tensor(t) = item {
            values.extend_from_slice(&t.data.values);
        } else {
            values.push(
                scalar(item)
                    .map_err(|code| Diagnostic::new(code, id))?
                    .1
                    .into_owned(),
            );
        }
    }
    Ok(Value::Tensor(Tensor {
        shape: output_shape(args),
        data: Vector {
            dtype: p.dtype,
            values,
        },
    }))
}

pub(crate) fn padded(args: &[&Value], id: &str) -> Result<(Value, Value), Diagnostic> {
    let p = plan(args, true, id)?;
    let inputs = &args[1..];
    let shape = output_shape(inputs);
    let fill = scalar(args[0]).map_err(|code| Diagnostic::new(code, id))?.1;
    let mut values = Vec::with_capacity(p.len);
    let mut valid = vec![false; p.len];
    let block = p.len / inputs.len();
    for (i, input) in inputs.iter().enumerate() {
        let Value::Tensor(t) = input else {
            unreachable!()
        };
        if t.data.values.is_empty() {
            continue;
        }
        // A nonempty block fits the element bound. Only axes with at
        // least two input positions need a stride for the row-major walk.
        let mut selected = Selection {
            base: i * block,
            len: t.data.values.len(),
            rank: t.shape.len(),
            strides: Vec::new(),
        };
        let mut stride = block;
        for (source, target) in t.shape.iter().zip(&shape[1..]) {
            stride /= target.parse::<usize>().expect("bounded output axis");
            let width = source.parse::<usize>().expect("bounded input axis");
            if width > 1 {
                selected.strides.push((width, stride));
            }
        }
        for (pos, value) in selected.offsets().zip(&t.data.values) {
            values.resize_with(pos, || fill.as_ref().to_owned());
            values.push(value.clone());
            valid[pos] = true;
        }
    }
    values.resize_with(p.len, || fill.as_ref().to_owned());
    Ok((
        Value::Tensor(Tensor {
            shape: shape.clone(),
            data: Vector {
                dtype: p.dtype,
                values,
            },
        }),
        Value::BoolTensor {
            shape,
            values: valid,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty(shape: Vec<String>) -> Value {
        Value::Tensor(Tensor {
            shape,
            data: Vector {
                dtype: Kind::F64,
                values: vec![],
            },
        })
    }

    #[test]
    fn repeated_empty_wires_charge_axis_headers_and_decimal_text() {
        for t in [
            empty(vec!["0".into(); 4096]),
            empty(vec!["0".repeat(1 << 20)]),
        ] {
            let Value::Tensor(tensor) = &t else {
                unreachable!()
            };
            let n = BYTE_BUDGET / strings_size(&tensor.shape) + 1;
            let mut args = vec![&t; n];
            assert_eq!(allocation(&args, false), BYTE_BUDGET + 1);
            let pad = Value::Number(0.0);
            args.insert(0, &pad);
            assert_eq!(allocation(&args, true), BYTE_BUDGET + 1);
        }
    }

    #[test]
    fn compares_numeric_extents_across_all_adjacent_inputs() {
        let a = empty(vec!["000".into(), "03".into()]);
        let b = empty(vec!["0".into(), "3".into()]);
        let c = empty(vec!["00".into(), "04".into()]);
        assert!(stack(&[&a, &b, &a], "stack").is_ok());
        assert_eq!(
            stack(&[&a, &b, &c], "stack"),
            Err(Diagnostic::new("SHAPE", "stack input=2"))
        );
    }
}

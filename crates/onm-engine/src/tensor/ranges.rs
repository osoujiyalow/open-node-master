//! Rank-preserving slices and joins. Plan against borrowed input metadata
//! before reserving or cloning any result buffers.
use super::{BYTE_BUDGET, MAX_ARRAY_LEN, Selection, reverse_axis, strings_size};
use onm_core::{Diagnostic, Op, Tensor, Value, Vector, tensor_index, tensor_length, tensor_size};

fn decimal_len(width: u64) -> usize {
    1 + width.checked_ilog10().unwrap_or(0) as usize
}

fn axis_error(code: &'static str, id: &str, axis: usize) -> Diagnostic {
    Diagnostic::new(code, &format!("{id} axis={axis}"))
}

fn range(
    width: &str,
    start: &str,
    count: Option<&str>,
    id: &str,
    axis: usize,
) -> Result<(u64, u64, u64), Diagnostic> {
    let invalid = || axis_error("INDEX", id, axis);
    let dimension = |s| tensor_length(s).map_err(|code| axis_error(code, id, axis));
    let width = dimension(width)?;
    let start = tensor_index(start)
        .ok()
        .and_then(|v| u64::try_from(v).ok())
        .ok_or_else(invalid)?;
    let remaining = width.checked_sub(start).ok_or_else(invalid)?;
    let count = count.map_or(Ok(remaining), dimension)?;
    if count > remaining {
        return Err(invalid());
    }
    Ok((width, start, count))
}

fn slice_plan(
    t: &Tensor,
    starts: &[String],
    counts: &[Option<String>],
    id: &str,
) -> Result<(Selection, usize), Diagnostic> {
    let size = t.data.values.len();
    let rank = t.shape.len();
    if starts.len() != rank || counts.len() != rank || tensor_size(&t.shape) != Ok(size as u64) {
        return Err(Diagnostic::new("SHAPE", id));
    }
    let mut selected = Selection {
        base: 0,
        len: usize::from(size != 0),
        rank,
        strides: Vec::new(),
    };
    let mut stride = size;
    let mut shape_bytes = 0;
    for axis in 0..rank {
        let (width, start, count) = range(
            &t.shape[axis],
            &starts[axis],
            counts[axis].as_deref(),
            id,
            axis,
        )?;
        shape_bytes += size_of::<String>() + decimal_len(count);
        // Zero anywhere in the shape implies no data. Still check every
        // axis, but never convert potentially enormous empty extents to usize.
        if selected.len == 0 || count == 0 {
            selected.len = 0;
            continue;
        }
        stride /= width as usize;
        selected.base += start as usize * stride;
        selected.len *= count as usize;
        if count > 1 {
            selected.strides.push((count as usize, stride));
        }
    }
    Ok((selected, shape_bytes))
}

pub(crate) fn slice_allocation(t: &Tensor, starts: &[String], counts: &[Option<String>]) -> usize {
    let Ok((selected, bytes)) = slice_plan(t, starts, counts, "") else {
        return 0;
    };
    selected.offsets().fold(bytes, |sum, i| {
        sum + size_of::<String>() + t.data.values[i].len()
    })
}

pub(crate) fn slice(
    t: &Tensor,
    starts: &[String],
    counts: &[Option<String>],
    id: &str,
) -> Result<Value, Diagnostic> {
    let (selected, _) = slice_plan(t, starts, counts, id)?;
    let mut shape = Vec::with_capacity(selected.rank);
    for axis in 0..selected.rank {
        let (_, _, count) = range(
            &t.shape[axis],
            &starts[axis],
            counts[axis].as_deref(),
            id,
            axis,
        )?;
        shape.push(count.to_string());
    }
    let values = selected
        .offsets()
        .map(|i| t.data.values[i].clone())
        .collect();
    Ok(Value::Tensor(Tensor {
        shape,
        data: Vector {
            dtype: t.data.dtype,
            values,
        },
    }))
}

struct Join {
    axis: usize,
    width: u64,
    position: Option<usize>,
    len: usize,
}

fn join_plan(op: &Op, a: &Tensor, b: &Tensor, id: &str) -> Result<Join, Diagnostic> {
    let mismatch = || Diagnostic::new("TYPE", id);
    if a.data.dtype != b.data.dtype || a.shape.len() != b.shape.len() {
        return Err(mismatch());
    }
    let (axis, position) = match op {
        Op::TensorInsert { position } if a.shape.len() == 1 => {
            let pos = tensor_index(position)
                .ok()
                .and_then(|v| usize::try_from(v).ok())
                .filter(|&i| i <= a.data.values.len())
                .ok_or_else(|| axis_error("INDEX", id, 0))?;
            (0, Some(pos))
        }
        Op::TensorConcat { axis } => {
            let i = reverse_axis(a, axis)
                .ok_or_else(|| Diagnostic::new("INDEX", &format!("{id} axis={axis}")))?;
            (i, None)
        }
        _ => return Err(mismatch()),
    };
    let mut width = 0;
    for (i, (left, right)) in a.shape.iter().zip(&b.shape).enumerate() {
        let invalid = || axis_error("SHAPE", id, i);
        let x = tensor_length(left).map_err(|_| invalid())?;
        let y = tensor_length(right).map_err(|_| invalid())?;
        if i == axis {
            width = x.checked_add(y).ok_or_else(invalid)?;
        } else if x != y {
            return Err(invalid());
        }
    }
    let len = a
        .data
        .values
        .len()
        .checked_add(b.data.values.len())
        .filter(|&n| n <= MAX_ARRAY_LEN)
        .ok_or_else(|| Diagnostic::new("LIMIT", id))?;
    Ok(Join {
        axis,
        width,
        position,
        len,
    })
}

pub(crate) fn join_allocation(op: &Op, a: &Tensor, b: &Tensor) -> usize {
    match join_plan(op, a, b, "") {
        Ok(plan) => {
            strings_size(&a.shape) - a.shape[plan.axis].len()
                + decimal_len(plan.width)
                + strings_size(&a.data.values)
                + strings_size(&b.data.values)
        }
        Err(e) if e.code == "LIMIT" => BYTE_BUDGET + 1,
        Err(_) => 0,
    }
}

pub(crate) fn join(op: &Op, a: &Tensor, b: &Tensor, id: &str) -> Result<Value, Diagnostic> {
    let plan = join_plan(op, a, b, id)?;
    let left = &a.data.values;
    let right = &b.data.values;
    let mut values = Vec::with_capacity(plan.len);
    if let Some(pos) = plan.position {
        values.extend_from_slice(&left[..pos]);
        values.extend_from_slice(right);
        values.extend_from_slice(&left[pos..]);
    } else if plan.len != 0 {
        // One contiguous block per input for each prefix of slower axes.
        // For a nonempty result the number of prefixes fits in plan.len.
        let groups = if plan.axis == 0 {
            1
        } else {
            tensor_size(&a.shape[..plan.axis]).map_err(|code| Diagnostic::new(code, id))? as usize
        };
        let l = left.len() / groups;
        let r = right.len() / groups;
        for i in 0..groups {
            values.extend_from_slice(&left[i * l..(i + 1) * l]);
            values.extend_from_slice(&right[i * r..(i + 1) * r]);
        }
    }
    let shape = a
        .shape
        .iter()
        .enumerate()
        .map(|(i, dim)| {
            if i == plan.axis {
                plan.width.to_string()
            } else {
                dim.clone()
            }
        })
        .collect();
    Ok(Value::Tensor(Tensor {
        shape,
        data: Vector {
            dtype: a.data.dtype,
            values,
        },
    }))
}

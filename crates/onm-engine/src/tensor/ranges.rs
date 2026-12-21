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

// A vector deletion and a row split remove one contiguous range. For a
// column split the same range (one element) is removed from every row.
struct Removal {
    axis: usize,
    remaining: u64,
    block: usize,
    start: usize,
    take: usize,
    removed: usize,
    unchanged: bool,
}

fn removal_plan(op: &Op, t: &Tensor, id: &str) -> Result<Removal, Diagnostic> {
    let (axis, position, count) = match op {
        Op::TensorDelete { start, count } if t.shape.len() == 1 => (0, start, count.as_str()),
        Op::TensorSplit {
            direction,
            position,
        } if t.shape.len() == 2 => (direction.axis(), position, "1"),
        _ => return Err(Diagnostic::new("TYPE", id)),
    };
    let len = t.data.values.len();
    if tensor_size(&t.shape) != Ok(len as u64) {
        return Err(Diagnostic::new("SHAPE", id));
    }
    if len > MAX_ARRAY_LEN {
        return Err(Diagnostic::new("LIMIT", id));
    }
    let (width, start, count) = range(&t.shape[axis], position, Some(count), id, axis)?;
    // Empty tensors can have a u64-sized nonempty axis. Adjust its metadata
    // without converting it to usize or iterating over that many empty rows.
    let (block, start, take) = if len == 0 {
        (1, 0, 0)
    } else {
        // A nonempty checked shape guarantees 0 < width <= len and the
        // selected interval lies within each complete block.
        let block = if axis == 0 { len } else { width as usize };
        let stride = block / width as usize;
        (block, start as usize * stride, count as usize * stride)
    };
    Ok(Removal {
        axis,
        remaining: width - count,
        block,
        start,
        take,
        removed: (len / block) * take,
        unchanged: count == 0,
    })
}

pub(crate) fn removal_allocation(op: &Op, t: &Tensor) -> usize {
    match removal_plan(op, t, "") {
        Ok(plan) => {
            // Each input element goes to exactly one output. Both shapes and
            // the port name are owned even when the secondary port is unused.
            let old = t.shape[plan.axis].len();
            let new = if plan.unchanged {
                old
            } else {
                decimal_len(plan.remaining)
            };
            strings_size(&t.data.values) + strings_size(&t.shape) - old
                + new
                + size_of::<String>()
                + decimal_len(plan.removed as u64)
                + onm_core::REMOVED_PORT.len()
        }
        Err(e) if e.code == "LIMIT" => BYTE_BUDGET + 1,
        Err(_) => 0,
    }
}

pub(crate) fn remove(op: &Op, t: &Tensor, id: &str) -> Result<(Value, Value), Diagnostic> {
    let plan = removal_plan(op, t, id)?;
    let mut kept = Vec::with_capacity(t.data.values.len() - plan.removed);
    let mut removed = Vec::with_capacity(plan.removed);
    for block in t.data.values.chunks_exact(plan.block) {
        let end = plan.start + plan.take;
        kept.extend_from_slice(&block[..plan.start]);
        removed.extend_from_slice(&block[plan.start..end]);
        kept.extend_from_slice(&block[end..]);
    }
    let shape = t
        .shape
        .iter()
        .enumerate()
        .map(|(i, dimension)| {
            if !plan.unchanged && i == plan.axis {
                plan.remaining.to_string()
            } else {
                dimension.clone()
            }
        })
        .collect();
    let output = |shape, values| {
        Value::Tensor(Tensor {
            shape,
            data: Vector {
                dtype: t.data.dtype,
                values,
            },
        })
    };
    Ok((
        output(shape, kept),
        output(vec![plan.removed.to_string()], removed),
    ))
}

//! ARR-018 and ARR-020 sample the original decimal strings without numeric conversion.
use super::{BYTE_BUDGET, MAX_ARRAY_LEN, strings_size};
use onm_core::{Diagnostic, Kind, Numeric, Tensor, Value, Vector, channel_count, tensor_size};
use std::collections::BTreeMap;

fn validate(t: &Tensor, id: &str) -> Result<usize, Diagnostic> {
    let len = t.data.values.len();
    if t.shape.len() != 1 {
        return Err(Diagnostic::new("TYPE", id));
    }
    if tensor_size(&t.shape) != Ok(len as u64) {
        return Err(Diagnostic::new("SHAPE", id));
    }
    if len > MAX_ARRAY_LEN {
        return Err(Diagnostic::new("LIMIT", id));
    }
    Ok(len)
}

fn digits(n: usize) -> usize {
    n.checked_ilog10().unwrap_or(0) as usize + 1
}

fn output<'a>(dtype: Kind, samples: impl ExactSizeIterator<Item = &'a String>) -> Value {
    Value::Tensor(Tensor {
        shape: vec![samples.len().to_string()],
        data: Vector {
            dtype,
            values: samples.cloned().collect(),
        },
    })
}

fn samples<'a>(
    t: &'a Tensor,
    start: &Value,
    step: &Value,
    id: &str,
) -> Result<impl ExactSizeIterator<Item = &'a String>, Diagnostic> {
    let len = validate(t, id)?;
    let error = |code| Diagnostic::new(code, id);
    if start.ty() != Kind::I64.scalar() || step.ty() != Kind::U64.scalar() {
        return Err(error("TYPE"));
    }
    let (Numeric::Int(from), Numeric::Int(by)) = (
        start.numeric().map_err(error)?,
        step.numeric().map_err(error)?,
    ) else {
        return Err(error("TYPE"));
    };
    if by == 0 {
        return Err(error("STEP_ZERO"));
    }
    let from = usize::try_from(from)
        .ok()
        .filter(|&i| i <= len)
        .ok_or_else(|| Diagnostic::new("INDEX", &format!("{id} axis=0")))?;
    // Any step >= len yields at most one sample. Bound the step before
    // converting to usize, including on 32-bit hosts and for u64::MAX.
    let step = by.min(len.max(1) as i128) as usize;
    Ok(t.data.values[from..].iter().step_by(step))
}

pub(crate) fn stride_allocation(t: &Tensor, start: &Value, step: &Value) -> usize {
    match samples(t, start, step, "") {
        Ok(items) => {
            let shape = size_of::<String>() + digits(items.len());
            items.fold(shape, |sum, s| sum + size_of::<String>() + s.len())
        }
        Err(e) if e.code == "LIMIT" => BYTE_BUDGET + 1,
        Err(_) => 0,
    }
}

pub(crate) fn stride(
    t: &Tensor,
    start: &Value,
    step: &Value,
    id: &str,
) -> Result<Value, Diagnostic> {
    Ok(output(t.data.dtype, samples(t, start, step, id)?))
}

pub(crate) fn channels_allocation(t: &Tensor, count: &str) -> usize {
    let Ok(k) = channel_count(count) else {
        return 0;
    };
    let len = t.data.values.len();
    if len > MAX_ARRAY_LEN {
        return BYTE_BUDGET + 1;
    }
    // Every item is cloned once. Even empty channels own their shape.
    let mut bytes = strings_size(&t.data.values);
    for i in 0..k {
        bytes += size_of::<String>() + digits(len / k + usize::from(i < len % k));
        if i != 0 {
            bytes += 2 + digits(i);
        }
    }
    // Reserve a node even for one secondary value, and allow for spare
    // slots and pointers in partially filled B-tree nodes at larger fan-out.
    if k > 1 {
        bytes += (3 * (k - 1)).max(12) * size_of::<(String, Value, usize)>();
    }
    bytes
}

pub(crate) fn channels(
    t: &Tensor,
    count: &str,
    id: &str,
) -> Result<(Value, BTreeMap<String, Value>), Diagnostic> {
    let len = validate(t, id)?;
    let k = channel_count(count).map_err(|code| Diagnostic::new(code, id))?;
    let channel = |i: usize| output(t.data.dtype, t.data.values[i.min(len)..].iter().step_by(k));
    let mut ports = BTreeMap::new();
    for i in 1..k {
        ports.insert(format!("ch{i}"), channel(i));
    }
    Ok((channel(0), ports))
}

pub(crate) fn mask_allocation(t: &Tensor, mask: &[bool]) -> usize {
    if t.data.values.len() != mask.len() {
        return 0;
    }
    // Both rank-one outputs own a decimal shape and a string per selected
    // element. Charge the index tensor even if its port is never consumed.
    let mut count = 0;
    let mut bytes = onm_core::INDICES_PORT.len();
    for (i, &keep) in mask.iter().enumerate() {
        if keep {
            count += 1;
            bytes += 2 * size_of::<String>() + t.data.values[i].len() + digits(i);
        }
    }
    bytes + 2 * (size_of::<String>() + digits(count))
}

pub(crate) fn mask(
    t: &Tensor,
    shape: &[String],
    mask: &[bool],
    id: &str,
) -> Result<(Value, Value), Diagnostic> {
    let len = validate(t, id)?;
    if shape.len() != 1 {
        return Err(Diagnostic::new("TYPE", id));
    }
    onm_core::check_bool_tensor(shape, mask).map_err(|code| Diagnostic::new(code, id))?;
    if len != mask.len() {
        return Err(Diagnostic::new(
            "MASK_LENGTH",
            &format!("{id} values={len} mask={}", mask.len()),
        ));
    }
    let count = mask.iter().filter(|&&v| v).count();
    let mut selected = Vec::with_capacity(count);
    let mut indices = Vec::with_capacity(count);
    for (i, &keep) in mask.iter().enumerate() {
        if keep {
            selected.push(t.data.values[i].clone());
            indices.push(i.to_string());
        }
    }
    let make = |dtype, values| {
        Value::Tensor(Tensor {
            shape: vec![count.to_string()],
            data: Vector { dtype, values },
        })
    };
    Ok((make(t.data.dtype, selected), make(Kind::U64, indices)))
}

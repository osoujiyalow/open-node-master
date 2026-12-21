//! Row-major reshaping and selection over the existing typed decimal payload.
//! Never allocate according to an unverified dimension or a user-supplied index.
use crate::{BYTE_BUDGET, eval::MAX_ARRAY_LEN, strings_size};
use onm_core::{Diagnostic, Kind, Rounding, Tensor, Value, Vector, tensor_index, tensor_size};
use std::borrow::Cow;

pub(super) mod ordering;
pub(super) mod ranges;
pub(super) mod sampling;
pub(super) mod stack;

/// TYP-009 copies raw numeric octets, including NUL and invalid UTF-8.
/// The evaluator has checked the tensor shape and length limit.
pub(super) fn to_bytes(t: &Tensor) -> Result<Value, &'static str> {
    if t.shape.len() != 1 || t.data.dtype != Kind::U8 {
        return Err("TYPE");
    }
    let mut bytes = Vec::with_capacity(t.data.values.len());
    for item in &t.data.values {
        let onm_core::Numeric::Int(n) = Kind::U8.parse(item)? else {
            return Err("TYPE");
        };
        bytes.push(u8::try_from(n).map_err(|_| "NUM_RANGE")?);
    }
    Ok(Value::Bytes { bytes })
}

pub(super) fn from_bytes(bytes: &[u8]) -> Value {
    Value::Tensor(Tensor {
        shape: vec![bytes.len().to_string()],
        data: Vector {
            dtype: Kind::U8,
            values: bytes.iter().map(u8::to_string).collect(),
        },
    })
}

pub(super) fn from_bytes_allocation(bytes: &[u8]) -> usize {
    if bytes.len() > MAX_ARRAY_LEN {
        return BYTE_BUDGET + 1;
    }
    let shape = size_of::<String>() + 1 + bytes.len().checked_ilog10().unwrap_or(0) as usize;
    bytes.iter().fold(shape, |total, byte| {
        total + size_of::<String>() + 1 + byte.checked_ilog10().unwrap_or(0) as usize
    })
}

/// TYP-013 positions are counted from the least significant bit. Build
/// ASCII in display order so the sole output buffer can become the string.
pub(super) fn bit_set(width: u32, t: &Tensor) -> Result<Value, &'static str> {
    if t.shape.len() != 1 || t.data.dtype != Kind::U32 {
        return Err("TYPE");
    }
    let len = onm_core::check_bit_width(width)?;
    let mut bits = vec![b'0'; len];
    for position in &t.data.values {
        let onm_core::Numeric::Int(n) = Kind::U32.parse(position)? else {
            return Err("TYPE");
        };
        let index = usize::try_from(n).map_err(|_| "BIT_RANGE")?;
        if index >= len {
            return Err("BIT_RANGE");
        }
        bits[len - 1 - index] = b'1';
    }
    Ok(Value::BitSet {
        width,
        bits: String::from_utf8(bits).expect("ASCII bit digits"),
    })
}

pub(super) fn reshape(shape: &[String], data: &Vector, id: &str) -> Result<Value, Diagnostic> {
    let count = tensor_size(shape).map_err(|code| Diagnostic::new(code, id))?;
    if count != data.values.len() as u64 {
        return Err(Diagnostic::new("SHAPE", id));
    }
    Ok(Value::Tensor(Tensor {
        shape: shape.to_vec(),
        data: data.clone(),
    }))
}

/// Matrix dimensions were validated against the flat payload by eval.
pub(super) fn transpose(t: &Tensor, id: &str) -> Result<Value, Diagnostic> {
    let [rows, cols] = t.shape.as_slice() else {
        return Err(Diagnostic::new("TYPE", id));
    };
    // An empty matrix can have a second extent larger than usize. Never
    // convert or iterate that extent just to swap the shape metadata.
    let values = if t.data.values.is_empty() {
        Vec::new()
    } else {
        let height = rows
            .parse::<usize>()
            .map_err(|_| Diagnostic::new("SHAPE", id))?;
        let width = cols
            .parse::<usize>()
            .map_err(|_| Diagnostic::new("SHAPE", id))?;
        (0..t.data.values.len())
            .map(|k| t.data.values[(k % height) * width + k / height].clone())
            .collect()
    };
    Ok(Value::Tensor(Tensor {
        shape: vec![cols.clone(), rows.clone()],
        data: Vector {
            dtype: t.data.dtype,
            values,
        },
    }))
}

struct Selection {
    base: usize,
    len: usize,
    rank: usize,
    // Only non-singleton, retained axes of a nonempty array require strides.
    // There can be at most log2(element count) such axes, regardless of rank.
    strides: Vec<(usize, usize)>,
}

impl Selection {
    fn new<'a>(
        t: &Tensor,
        indices: impl ExactSizeIterator<Item = Option<&'a str>>,
        id: &str,
    ) -> Result<Self, Diagnostic> {
        let shape_error = || Diagnostic::new("SHAPE", id);
        let size = t.data.values.len();
        if indices.len() != t.shape.len() || tensor_size(&t.shape) != Ok(size as u64) {
            return Err(shape_error());
        }
        let mut selected = Self {
            base: 0,
            len: usize::from(size != 0),
            rank: 0,
            strides: Vec::new(),
        };
        let mut stride = size;
        for (axis, (dim, index)) in t.shape.iter().zip(indices).enumerate() {
            let width = dim.parse::<u64>().map_err(|_| shape_error())?;
            let coordinate = match index {
                Some(text) => {
                    let value = tensor_index(text)
                        .ok()
                        .and_then(|i| u64::try_from(i).ok())
                        .filter(|&i| i < width)
                        .ok_or_else(|| Diagnostic::new("INDEX", &format!("{id} axis={axis}")))?;
                    Some(value)
                }
                None => {
                    selected.rank += 1;
                    None
                }
            };
            // A zero extent makes the entire result empty. Still validate
            // every specified axis, including dimensions larger than usize.
            if size == 0 {
                continue;
            }
            // For a nonempty tensor each dimension and every partial product
            // fit the checked input length. The last dimension has stride 1.
            let width = width as usize;
            stride /= width;
            if let Some(i) = coordinate {
                selected.base += i as usize * stride;
            } else if width > 1 {
                selected.strides.push((width, stride));
                selected.len *= width;
            }
        }
        Ok(selected)
    }

    fn offsets(&self) -> impl ExactSizeIterator<Item = usize> + '_ {
        (0..self.len).map(move |mut ordinal| {
            let mut offset = self.base;
            for &(width, stride) in self.strides.iter().rev() {
                offset += (ordinal % width) * stride;
                ordinal /= width;
            }
            offset
        })
    }
}

fn retained<'a>(t: &'a Tensor, indices: &'a [Option<String>]) -> impl Iterator<Item = &'a String> {
    t.shape
        .iter()
        .zip(indices)
        .filter_map(|(dim, index)| index.is_none().then_some(dim))
}

/// Reserve only the selected elements and shape, before parallel evaluation.
/// Invalid indices are reported by evaluation in normal diagnostic order.
pub(super) fn allocation(t: &Tensor, indices: &[Option<String>]) -> usize {
    let Ok(selected) = Selection::new(t, indices.iter().map(Option::as_deref), "") else {
        return 0;
    };
    if selected.rank == 0 {
        // A typed scalar may be canonicalized from exponent notation (f32).
        return 64;
    }
    retained(t, indices)
        .chain(selected.offsets().map(|i| &t.data.values[i]))
        .map(|s| size_of::<String>() + s.len())
        .sum()
}

pub(super) fn index(t: &Tensor, indices: &[Option<String>], id: &str) -> Result<Value, Diagnostic> {
    let selected = Selection::new(t, indices.iter().map(Option::as_deref), id)?;
    let dtype = t.data.dtype;
    if selected.rank == 0 {
        let text = &t.data.values[selected.base];
        return dtype
            .parse(text)
            .and_then(|n| dtype.convert(n, Rounding::Exact))
            .map_err(|code| Diagnostic::new(code, id));
    }
    let mut shape = Vec::with_capacity(selected.rank);
    shape.extend(retained(t, indices).cloned());
    let values = selected
        .offsets()
        .map(|i| t.data.values[i].clone())
        .collect();
    Ok(Value::Tensor(Tensor {
        shape,
        data: Vector { dtype, values },
    }))
}

// Typed decimal strings are already lossless. Do not round integers through
// f64 or canonicalize away negative zero when constructing a tensor.
fn scalar(value: &Value) -> Result<(Kind, Cow<'_, str>), &'static str> {
    match value {
        Value::Number(x) if x.is_finite() => Ok((Kind::F64, Cow::Owned(x.to_string()))),
        Value::Number(_) => Err("NON_FINITE"),
        Value::Typed(s) => Ok((s.dtype, Cow::Borrowed(&s.value))),
        _ => Err("TYPE"),
    }
}

struct Fill<'a> {
    dtype: Kind,
    text: Cow<'a, str>,
    count: usize,
    bytes: usize,
}

fn plan_fill<'a>(shape: &[String], value: &'a Value) -> Result<Fill<'a>, &'static str> {
    let count = tensor_size(shape)?;
    if count > MAX_ARRAY_LEN as u64 {
        return Err("LIMIT");
    }
    let count = count as usize;
    let (dtype, text) = scalar(value)?;
    let bytes = (size_of::<String>() + text.len())
        .checked_mul(count)
        .and_then(|data| data.checked_add(strings_size(shape)))
        .filter(|&bytes| bytes <= BYTE_BUDGET)
        .ok_or("LIMIT")?;
    Ok(Fill {
        dtype,
        text,
        count,
        bytes,
    })
}

pub(super) fn fill_allocation(shape: &[String], value: &Value) -> usize {
    match plan_fill(shape, value) {
        Ok(plan) => plan.bytes,
        // Reject oversized output before dispatch, including parallel fan-out.
        Err("LIMIT") => BYTE_BUDGET + 1,
        Err(_) => 0,
    }
}

pub(super) fn fill(shape: &[String], value: &Value, id: &str) -> Result<Value, Diagnostic> {
    let plan = plan_fill(shape, value).map_err(|code| Diagnostic::new(code, id))?;
    let values = if plan.count == 0 {
        Vec::new()
    } else {
        vec![plan.text.as_ref().to_owned(); plan.count]
    };
    Ok(Value::Tensor(Tensor {
        shape: shape.to_vec(),
        data: Vector {
            dtype: plan.dtype,
            values,
        },
    }))
}

fn replacement<'a>(
    t: &Tensor,
    indices: &[String],
    value: &'a Value,
    id: &str,
) -> Result<(usize, Cow<'a, str>), Diagnostic> {
    let (dtype, text) = scalar(value).map_err(|code| Diagnostic::new(code, id))?;
    if dtype != t.data.dtype {
        return Err(Diagnostic::new("TYPE", id));
    }
    let selected = Selection::new(t, indices.iter().map(|s| Some(s.as_str())), id)?;
    Ok((selected.base, text))
}

pub(super) fn replace_allocation(t: &Tensor, indices: &[String], value: &Value) -> usize {
    let Ok((i, text)) = replacement(t, indices, value, "") else {
        return 0;
    };
    strings_size(&t.shape) + strings_size(&t.data.values) - t.data.values[i].len() + text.len()
}

pub(super) fn replace(
    t: &Tensor,
    indices: &[String],
    value: &Value,
    id: &str,
) -> Result<Value, Diagnostic> {
    let (at, text) = replacement(t, indices, value, id)?;
    // Do not temporarily clone the old payload at the replaced position.
    let values = t
        .data
        .values
        .iter()
        .enumerate()
        .map(|(i, old)| {
            if i == at {
                text.as_ref().to_owned()
            } else {
                old.clone()
            }
        })
        .collect();
    Ok(Value::Tensor(Tensor {
        shape: t.shape.clone(),
        data: Vector {
            dtype: t.data.dtype,
            values,
        },
    }))
}

pub(super) fn reverse_axis(t: &Tensor, axis: &str) -> Option<usize> {
    usize::try_from(tensor_index(axis).ok()?)
        .ok()
        .filter(|&i| i < t.shape.len())
}

pub(super) fn reverse(t: &Tensor, axis: &str, id: &str) -> Result<Value, Diagnostic> {
    let axis = reverse_axis(t, axis)
        .ok_or_else(|| Diagnostic::new("INDEX", &format!("{id} axis={axis}")))?;
    if t.data.values.is_empty() {
        // Other dimensions need not fit in usize for a zero-element tensor.
        return Ok(Value::Tensor(t.clone()));
    }
    // The checked shape has a nonzero product equal to the payload length.
    // Each group contains the selected axis and all faster varying axes.
    let dim = |s: &String| s.parse::<usize>().map_err(|_| Diagnostic::new("SHAPE", id));
    let width = dim(&t.shape[axis])?;
    let stride = t.shape[axis + 1..]
        .iter()
        .try_fold(1usize, |n, s| Ok::<_, Diagnostic>(n * dim(s)?))?;
    let mut out = t.clone();
    if width > 1 {
        for group in out.data.values.chunks_exact_mut(width * stride) {
            group.reverse();
            // Restore the original order inside each faster-varying block.
            if stride > 1 {
                for block in group.chunks_exact_mut(stride) {
                    block.reverse();
                }
            }
        }
    }
    Ok(Value::Tensor(out))
}

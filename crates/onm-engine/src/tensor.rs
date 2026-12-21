//! Row-major reshaping and selection over the existing typed decimal payload.
//! Never allocate according to an unverified dimension or a user-supplied index.
use onm_core::{Diagnostic, Rounding, Tensor, Value, Vector, tensor_index, tensor_size};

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
    fn new(t: &Tensor, indices: &[Option<String>], id: &str) -> Result<Self, Diagnostic> {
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
    let Ok(selected) = Selection::new(t, indices, "") else {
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
    let selected = Selection::new(t, indices, id)?;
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

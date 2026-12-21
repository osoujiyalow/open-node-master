//! TYP-016 immutable ordered sets. Keys are integers in the declared
//! domain, never converted through a floating-point representation.
use onm_core::{Kind, Numeric, Value, Vector};

pub(super) fn allocation(input: &Value) -> usize {
    match input {
        Value::Tensor(t) if t.data.dtype.is_integer() && t.shape.len() == 1 => {
            // sort_unstable works in place. Canonical decimal text cannot
            // be longer than the original spelling, and dedup can only shrink.
            crate::strings_size(&t.data.values) + t.data.values.len() * size_of::<i128>()
        }
        Value::BoolTensor { .. } => 2 * size_of::<bool>(),
        _ => 0,
    }
}

fn key(dtype: Kind, text: &str) -> Result<i128, &'static str> {
    match dtype.parse(text)? {
        Numeric::Int(n) => Ok(n),
        Numeric::Float(_) => Err("TYPE"),
    }
}

// eval has already checked shape and element limits.
pub(super) fn make(input: &Value) -> Result<Value, &'static str> {
    match input {
        Value::Tensor(t) if t.data.dtype.is_integer() && t.shape.len() == 1 => {
            let dtype = t.data.dtype;
            let mut keys = Vec::with_capacity(t.data.values.len());
            for text in &t.data.values {
                keys.push(key(dtype, text)?);
            }
            keys.sort_unstable();
            keys.dedup();
            let values = keys.iter().map(i128::to_string).collect();
            Ok(Value::Set {
                set: Vector { dtype, values },
            })
        }
        Value::BoolTensor { shape, values } if shape.len() == 1 => {
            let mut bool_set = Vec::with_capacity(2);
            for b in [false, true] {
                if values.contains(&b) {
                    bool_set.push(b);
                }
            }
            Ok(Value::BoolSet { bool_set })
        }
        _ => Err("TYPE"),
    }
}

pub(super) fn contains(input: &Value, needle: &Value) -> Result<Value, &'static str> {
    let found = match (input, needle) {
        (Value::BoolSet { bool_set }, Value::Bool(b)) => bool_set.contains(b),
        (Value::Set { set }, Value::Typed(x)) if set.dtype.is_integer() && x.dtype == set.dtype => {
            let target = key(x.dtype, &x.value)?;
            // Only the logarithmic search path needs parsing. Propagate a
            // corrupt key as a diagnostic rather than treating it as absent.
            let mut rest = set.values.as_slice();
            while !rest.is_empty() {
                let mid = rest.len() / 2;
                let value = key(set.dtype, &rest[mid]).map_err(|_| "SET_INVALID")?;
                match value.cmp(&target) {
                    std::cmp::Ordering::Equal => return Ok(Value::Bool(true)),
                    std::cmp::Ordering::Less => rest = &rest[mid + 1..],
                    std::cmp::Ordering::Greater => rest = &rest[..mid],
                }
            }
            false
        }
        _ => return Err("TYPE"),
    };
    Ok(Value::Bool(found))
}

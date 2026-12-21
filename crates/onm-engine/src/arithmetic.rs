use onm_core::{Kind, Numeric, Op, Rounding, Value, tensor_length};
use std::cmp::Ordering;

fn real(x: Numeric) -> f64 {
    match x {
        Numeric::Int(i) => i as f64,
        Numeric::Float(f) => f,
    }
}

fn common(a: &Value, b: &Value, division: bool) -> Result<Kind, &'static str> {
    a.ty().numeric()?.common(b.ty().numeric()?, division)
}

// LOG-001..006 allow unordered comparisons of in-memory NaNs. All other
// numeric validation, including rejection of infinities, remains unchanged.
fn operand(v: &Value) -> Result<Numeric, &'static str> {
    match v.numeric() {
        Err("NON_FINITE") => {
            let nan = match v {
                Value::Number(x) => x.is_nan(),
                Value::Typed(x) => x.value.parse::<f64>().is_ok_and(f64::is_nan),
                _ => false,
            };
            if nan {
                Ok(Numeric::Float(f64::NAN))
            } else {
                Err("NON_FINITE")
            }
        }
        result => result,
    }
}

pub(crate) fn compare(op: &Op, a: &Value, b: &Value) -> Result<Value, &'static str> {
    if matches!(op, Op::Equal | Op::NotEqual) {
        let index = |value: Option<&str>| value.map(tensor_length).transpose().map_err(|_| "INDEX");
        let equal = match (a, b) {
            (Value::Bool(x), Value::Bool(y)) => Some(x == y),
            (Value::Text(x), Value::Text(y)) => Some(x == y),
            (Value::IndexOption { index: x }, Value::IndexOption { index: y }) => {
                Some(index(x.as_deref())? == index(y.as_deref())?)
            }
            _ => None,
        };
        if let Some(equal) = equal {
            return Ok(Value::Bool(equal == matches!(op, Op::Equal)));
        }
    }
    // Select by declared domains before inspecting either value. Integer
    // pairs must never be narrowed through f64, even for equality.
    common(a, b, false)?;
    let order = match (operand(a)?, operand(b)?) {
        (Numeric::Int(x), Numeric::Int(y)) => Some(x.cmp(&y)),
        (x, y) => real(x).partial_cmp(&real(y)),
    };
    Ok(Value::Bool(match op {
        Op::Equal => order == Some(Ordering::Equal),
        Op::NotEqual => order != Some(Ordering::Equal),
        Op::Greater => order.is_some_and(Ordering::is_gt),
        Op::GreaterEqual => order.is_some_and(Ordering::is_ge),
        Op::Less => order.is_some_and(Ordering::is_lt),
        Op::LessEqual => order.is_some_and(Ordering::is_le),
        _ => return Err("TYPE"),
    }))
}

pub fn binary(op: &Op, a: &Value, b: &Value) -> Result<Value, &'static str> {
    let ty = common(a, b, matches!(op, Op::Divide))?;
    let (x, y) = (a.numeric()?, b.numeric()?);
    if let (Numeric::Int(x), Numeric::Int(y)) = (x, y) {
        if !matches!(op, Op::Divide) {
            let n = match op {
                Op::Add => x.checked_add(y),
                Op::Subtract => x.checked_sub(y),
                Op::Multiply => x.checked_mul(y),
                _ => return Err("TYPE"),
            }
            .ok_or("NUM_RANGE")?;
            return ty.convert(Numeric::Int(n), Rounding::Exact);
        }
    }
    let (a, b) = (real(x), real(y));
    // The common type is chosen before reading the values. All operands
    // converted here are exactly representable in the selected format.
    let f = match op {
        Op::Divide if b == 0.0 => return Err("DIV_ZERO"),
        Op::Divide => a / b,
        Op::Add if ty == Kind::F32 => f64::from(a as f32 + b as f32),
        Op::Subtract if ty == Kind::F32 => f64::from(a as f32 - b as f32),
        Op::Multiply if ty == Kind::F32 => f64::from(a as f32 * b as f32),
        Op::Add => a + b,
        Op::Subtract => a - b,
        Op::Multiply => a * b,
        _ => return Err("TYPE"),
    };
    ty.convert(Numeric::Float(f), Rounding::Exact)
}

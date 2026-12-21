use onm_core::{Kind, Numeric, Op, Rounding, Value};

fn real(x: Numeric) -> f64 {
    match x {
        Numeric::Int(i) => i as f64,
        Numeric::Float(f) => f,
    }
}
pub fn binary(op: &Op, a: &Value, b: &Value) -> Result<Value, &'static str> {
    let ty = a
        .ty()
        .numeric()?
        .common(b.ty().numeric()?, matches!(op, Op::Divide))?;
    // The graph's finite-only serialization rules are unchanged. For an
    // in-memory LOG-005 comparison, preserve NaN through the IEEE comparison.
    let operand = |v: &Value| match v.numeric() {
        Err("NON_FINITE") if matches!(op, Op::GreaterEqual) => {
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
    };
    let (x, y) = (operand(a)?, operand(b)?);
    if let (Numeric::Int(x), Numeric::Int(y)) = (x, y) {
        if !matches!(op, Op::Divide) {
            let n = match op {
                Op::Greater => return Ok(Value::Bool(x > y)),
                Op::GreaterEqual => return Ok(Value::Bool(x >= y)),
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
        Op::Greater => return Ok(Value::Bool(a > b)),
        Op::GreaterEqual => return Ok(Value::Bool(a >= b)),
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

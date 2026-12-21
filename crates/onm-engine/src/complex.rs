//! NUM-022/023 complex components share a precision, never an arithmetic
//! expression: combining them cannot propagate an infinity or NaN across axes.
use onm_core::{Kind, Scalar, Value, complex_component};

fn component(value: &Value) -> Result<f64, &'static str> {
    match value {
        Value::Number(x) => Ok(*x),
        Value::Typed(x) => complex_component(x.dtype, &x.value),
        _ => Err("TYPE"),
    }
}

fn decimal(dtype: Kind, x: f64) -> String {
    if dtype == Kind::F32 {
        (x as f32).to_string()
    } else {
        x.to_string()
    }
}

/// Combine floating-point scalars, widening mixed inputs to f64. Each f32
/// literal is rounded at its declared precision before it is widened.
/// In-memory components may independently be NaN, infinite or signed zero.
pub fn make_complex(real: &Value, imaginary: &Value) -> Result<Value, &'static str> {
    let (a, b) = (real.ty().numeric()?, imaginary.ty().numeric()?);
    if a.is_integer() || b.is_integer() {
        return Err("TYPE");
    }
    let dtype = a.common(b, false)?;
    Ok(Value::Complex {
        dtype,
        real: decimal(dtype, component(real)?),
        imaginary: decimal(dtype, component(imaginary)?),
    })
}

/// Extract real and imaginary components in that order, retaining the
/// common precision and each component's sign of zero.
pub fn split_complex(input: &Value) -> Result<(Value, Value), &'static str> {
    let Value::Complex {
        dtype,
        real,
        imaginary,
    } = input
    else {
        return Err("TYPE");
    };
    let scalar = |text: &str| {
        let x = complex_component(*dtype, text)?;
        Ok::<_, &'static str>(if *dtype == Kind::F32 {
            Value::Typed(Scalar {
                dtype: *dtype,
                value: decimal(*dtype, x),
            })
        } else {
            Value::Number(x)
        })
    };
    Ok((scalar(real)?, scalar(imaginary)?))
}

// The shortest decimal in fixed notation can contain hundreds of leading
// zeros for the smallest negative subnormal. Include the sign and "0.".
fn decimal_bound(dtype: Kind) -> usize {
    match dtype {
        Kind::F32 => 48,
        Kind::F64 => 327,
        _ => 0,
    }
}

pub(crate) fn make_allocation(a: &Value, b: &Value) -> usize {
    match (a.ty().numeric(), b.ty().numeric()) {
        (Ok(x), Ok(y)) => x.common(y, false).map_or(0, |k| 2 * decimal_bound(k)),
        _ => 0,
    }
}

pub(crate) fn split_allocation(dtype: Kind) -> usize {
    let scalars = if dtype == Kind::F32 {
        2 * decimal_bound(dtype)
    } else {
        0
    };
    scalars + onm_core::IMAGINARY_PORT.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_limits_cover_subnormal_outputs_and_promoted_f32() {
        let x = Value::Number(-f64::from_bits(1));
        let y = Value::Typed(Scalar {
            dtype: Kind::F32,
            value: "-1e-45".into(),
        });
        for (a, b) in [(&x, &x), (&y, &x), (&y, &y)] {
            let z = make_complex(a, b).unwrap();
            assert!(crate::size(&z) <= make_allocation(a, b));
            let (real, imaginary) = split_complex(&z).unwrap();
            assert_eq!(
                component(&real).unwrap().to_bits(),
                component(a).unwrap().to_bits()
            );
            assert_eq!(
                component(&imaginary).unwrap().to_bits(),
                component(b).unwrap().to_bits()
            );
            let Value::Complex { dtype, .. } = z else {
                unreachable!()
            };
            assert!(
                crate::size(&real) + crate::size(&imaginary) + onm_core::IMAGINARY_PORT.len()
                    <= split_allocation(dtype)
            );
        }
    }
}

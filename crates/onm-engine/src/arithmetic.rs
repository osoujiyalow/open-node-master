use onm_core::{
    BitDirection, Kind, Numeric, Op, QuotientRounding, Rounding, Type, Value, tensor_length,
};
use std::{
    cmp::Ordering,
    ops::{BitAnd, BitXor, Not},
};

fn real(x: Numeric) -> f64 {
    match x {
        Numeric::Int(i) => i as f64,
        Numeric::Float(f) => f,
    }
}

fn common(a: &Value, b: &Value, division: bool) -> Result<Kind, &'static str> {
    a.ty().numeric()?.common(b.ty().numeric()?, division)
}

// LOG-001..008 allow unordered comparisons of in-memory NaNs. All other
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
    let order = ordering(operand(a)?, operand(b)?);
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

// Only call after checking the full declared domains for a lossless promotion.
fn ordering(a: Numeric, b: Numeric) -> Option<Ordering> {
    match (a, b) {
        (Numeric::Int(x), Numeric::Int(y)) => Some(x.cmp(&y)),
        (x, y) => real(x).partial_cmp(&real(y)),
    }
}

fn range_type(x: &Value, lo: &Value, hi: &Value) -> Result<Kind, &'static str> {
    x.ty()
        .numeric()?
        .common_three(lo.ty().numeric()?, hi.ty().numeric()?)
}

// Account for the canonical output even when an input uses a short exponent.
fn scalar_bytes(kind: Kind) -> usize {
    match kind {
        Kind::F64 => 0,
        Kind::F32 => 64,
        _ => 20,
    }
}

pub(crate) fn clamp_allocation(x: &Value, lo: &Value, hi: &Value) -> usize {
    range_type(x, lo, hi).map_or(0, scalar_bytes)
}

pub(crate) fn range(op: &Op, x: &Value, lo: &Value, hi: &Value) -> Result<Value, &'static str> {
    let ty = range_type(x, lo, hi)?;
    // Bounds are configuration. Validate them before inspecting x, including
    // when an invalid interval and a missing/invalid numeric value coincide.
    let (lo, hi) = (operand(lo)?, operand(hi)?);
    if !ordering(lo, hi).is_some_and(Ordering::is_le) {
        return Err("INVALID_BOUNDS");
    }
    let x = operand(x)?;
    let lower = ordering(x, lo);
    let upper = ordering(x, hi);
    match op {
        Op::InRange {
            include_lower,
            include_upper,
        } => {
            let above = lower == Some(Ordering::Greater)
                || (*include_lower && lower == Some(Ordering::Equal));
            let below =
                upper == Some(Ordering::Less) || (*include_upper && upper == Some(Ordering::Equal));
            Ok(Value::Bool(above && below))
        }
        Op::Clamp => {
            let result = match (lower, upper) {
                (None, _) | (_, None) => return Err("NON_FINITE"),
                (Some(Ordering::Less), _) => lo,
                (_, Some(Ordering::Greater)) => hi,
                _ => x,
            };
            ty.convert(result, Rounding::Exact)
        }
        _ => Err("TYPE"),
    }
}

pub(crate) fn select_allocation(condition: bool, yes: &Value, no: &Value) -> usize {
    match common(yes, no, false) {
        Ok(ty) => scalar_bytes(ty),
        Err(_) if yes.ty() == no.ty() && yes.ty() != Type::Enum => {
            crate::size(if condition { yes } else { no })
        }
        _ => 0,
    }
}

/// The evaluator has already checked both inputs, including the unselected
/// side. Clone only the chosen buffer and convert numbers to the common type.
pub(crate) fn select(condition: bool, yes: &Value, no: &Value) -> Result<Value, &'static str> {
    let chosen = if condition { yes } else { no };
    if yes.ty() == no.ty() && yes.ty() != Type::Enum && yes.ty().numeric().is_err() {
        return Ok(chosen.clone());
    }
    common(yes, no, false)?.convert(chosen.numeric()?, Rounding::Exact)
}

// Bit operations are evaluated at the declared width, without promoting
// either input. In particular, !1_u8 and !1_i8 have different results.
fn bits<T>(op: &Op, inputs: &[&Value]) -> Result<i128, &'static str>
where
    T: TryFrom<i128> + Into<i128> + BitAnd<Output = T> + BitXor<Output = T> + Not<Output = T>,
{
    let integer = |value: &Value| match value.numeric()? {
        Numeric::Int(n) => T::try_from(n).map_err(|_| "NUM_RANGE"),
        Numeric::Float(_) => Err("TYPE"),
    };
    let result = match (op, inputs) {
        (Op::BitNot, [a]) => !integer(a)?,
        (Op::BitAnd, [a, b]) => integer(a)? & integer(b)?,
        (Op::BitXor, [a, b]) => integer(a)? ^ integer(b)?,
        _ => return Err("ARITY"),
    };
    Ok(result.into())
}

pub(crate) fn bitwise(op: &Op, inputs: &[&Value]) -> Result<Value, &'static str> {
    let Some(Value::Typed(first)) = inputs.first() else {
        return Err("TYPE");
    };
    let dtype = first.dtype;
    if inputs.iter().any(|v| v.ty() != dtype.scalar()) {
        return Err("TYPE");
    }
    let result = match dtype {
        Kind::I8 => bits::<i8>(op, inputs),
        Kind::I16 => bits::<i16>(op, inputs),
        Kind::I32 => bits::<i32>(op, inputs),
        Kind::I64 => bits::<i64>(op, inputs),
        Kind::U8 => bits::<u8>(op, inputs),
        Kind::U16 => bits::<u16>(op, inputs),
        Kind::U32 => bits::<u32>(op, inputs),
        Kind::U64 => bits::<u64>(op, inputs),
        Kind::F32 | Kind::F64 => Err("TYPE"),
    }?;
    dtype.convert(Numeric::Int(result), Rounding::Exact)
}

pub(crate) fn bit_field(op: &Op, inputs: &[&Value]) -> Result<Value, &'static str> {
    let [Value::Typed(first), rest @ ..] = inputs else {
        return Err("TYPE");
    };
    let dtype = first.dtype;
    let width = u64::from(dtype.unsigned_width().ok_or("TYPE")?);
    let mask = u64::MAX >> (64 - width);
    let Numeric::Int(x) = first.dtype.parse(&first.value)? else {
        return Err("TYPE");
    };
    let x = u64::try_from(x).map_err(|_| "NUM_RANGE")?;
    let count = |v: &Value| {
        if v.ty() != Kind::U64.scalar() {
            return Err("TYPE");
        }
        let Numeric::Int(n) = v.numeric()? else {
            return Err("TYPE");
        };
        u64::try_from(n).map_err(|_| "NUM_RANGE")
    };
    let result = match (op, rest) {
        (Op::BitShift { direction }, [k]) => {
            let k = count(k)?;
            if k >= width {
                return Err("BIT_RANGE");
            }
            match direction {
                BitDirection::Left => (x << k) & mask,
                BitDirection::Right => x >> k,
            }
        }
        (Op::BitRotate { direction }, [k]) => {
            let k = count(k)? % width;
            // A zero rotation must not shift the complementary half by 64.
            match direction {
                _ if k == 0 => x,
                BitDirection::Left => ((x << k) | (x >> (width - k))) & mask,
                BitDirection::Right => ((x >> k) | (x << (width - k))) & mask,
            }
        }
        (Op::BitExtract, [p, n]) => {
            let (p, n) = (count(p)?, count(n)?);
            if p >= width || n == 0 || n > width - p {
                return Err("BIT_RANGE");
            }
            (x >> p) & (u64::MAX >> (64 - n))
        }
        _ => return Err("ARITY"),
    };
    dtype.convert(Numeric::Int(result.into()), Rounding::Exact)
}

pub(crate) fn fixed_point(value: &Value, fraction_bits: u8) -> Result<Value, &'static str> {
    let dtype = value.ty().numeric()?;
    let Numeric::Int(n) = value.numeric()? else {
        return Err("TYPE");
    };
    // Canonicalize signed zero and leading digits in the integer domain.
    // Use the same exact formatter as validation of stored state.
    let raw = n.to_string();
    let decimal = onm_core::fixed_decimal(dtype, fraction_bits, &raw)?;
    Ok(Value::Fixed {
        dtype,
        fraction_bits,
        raw,
        decimal,
    })
}

/// NUM-010..020 accept f64 only, including typed f64 literals. Reject
/// non-finite arguments before domain checks, even when a library function
/// would hide them (e.g. NaN raised to the power zero).
pub(crate) fn math(op: &Op, inputs: &[&Value]) -> Result<Value, &'static str> {
    use onm_core::TrigFunction;
    let number = |v: &Value| {
        if v.ty() != Type::Number {
            return Err("TYPE");
        }
        match v.numeric()? {
            Numeric::Float(x) => Ok(x),
            Numeric::Int(_) => Err("TYPE"),
        }
    };
    let y = match (op, inputs) {
        (Op::Power, [x, y]) => {
            let (x, y) = (number(x)?, number(y)?);
            if (x == 0.0 && y <= 0.0) || (x < 0.0 && y.fract() != 0.0) {
                return Err("DOMAIN");
            }
            x.powf(y)
        }
        (Op::Sqrt, [x]) => {
            let x = number(x)?;
            if x < 0.0 {
                return Err("DOMAIN");
            }
            // Canonicalize both signed zeros to positive zero.
            x.abs().sqrt()
        }
        (Op::Log, [x] | [x, _]) => {
            let x = number(x)?;
            let base = inputs.get(1).copied().map(number).transpose()?;
            if x <= 0.0 || base.is_some_and(|b| b <= 0.0 || b == 1.0) {
                return Err("DOMAIN");
            }
            base.map_or_else(|| x.ln(), |b| x.log(b))
        }
        // Round in f64 so large integral inputs and signed zeros survive.
        (Op::RoundEven, [x]) => number(x)?.round_ties_even(),
        (Op::Ceil, [x]) => number(x)?.ceil(),
        (Op::Floor, [x]) => number(x)?.floor(),
        (Op::Exp, [x]) => number(x)?.exp(),
        (Op::Sin, [x]) => number(x)?.sin(),
        (Op::Cos, [x]) => number(x)?.cos(),
        (Op::Tan, [x]) => number(x)?.tan(),
        (Op::InverseTrig { function }, [x]) => {
            let x = number(x)?;
            match function {
                TrigFunction::Atan => x.atan(),
                _ if !(-1.0..=1.0).contains(&x) => return Err("DOMAIN"),
                TrigFunction::Asin => x.asin(),
                TrigFunction::Acos => x.acos(),
            }
        }
        _ => return Err("ARITY"),
    };
    if !y.is_finite() {
        return Err("NUM_RANGE");
    }
    Ok(Value::Number(y))
}

pub(crate) fn unary_allocation(x: &Value) -> usize {
    x.ty().numeric().map_or(0, scalar_bytes)
}

pub(crate) fn unary(op: &Op, x: &Value) -> Result<Value, &'static str> {
    let ty = x.ty().numeric()?;
    let result = match (op, x.numeric()?) {
        (Op::Negate, Numeric::Int(n)) if ty.unsigned_width().is_none() => Numeric::Int(-n),
        (Op::Absolute, Numeric::Int(n)) => Numeric::Int(n.abs()),
        (Op::Negate, Numeric::Float(f)) => Numeric::Float(-f),
        (Op::Absolute, Numeric::Float(f)) => Numeric::Float(f.abs()),
        (Op::Reciprocal, Numeric::Float(f)) if ty == Kind::F64 => {
            if f == 0.0 {
                return Err("DIV_ZERO");
            }
            Numeric::Float(f.recip())
        }
        _ => return Err("TYPE"),
    };
    ty.convert(result, Rounding::Exact)
}

pub(crate) fn div_rem(
    a: &Value,
    b: &Value,
    rounding: QuotientRounding,
) -> Result<(Value, Value), &'static str> {
    let (left, right) = (a.ty().numeric()?, b.ty().numeric()?);
    if !left.is_integer() || !right.is_integer() {
        return Err("TYPE");
    }
    let ty = left.common(right, false)?;
    let (Numeric::Int(x), Numeric::Int(y)) = (a.numeric()?, b.numeric()?) else {
        return Err("TYPE");
    };
    if y == 0 {
        return Err("DIV_ZERO");
    }
    // All operand domains fit in 64 bits. Compute even i64::MIN / -1 in
    // i128 and range-check both outputs in the common type before publishing.
    let (mut q, mut r) = (x / y, x % y);
    if matches!(rounding, QuotientRounding::Floor) && r != 0 && (x < 0) != (y < 0) {
        q -= 1;
        r += y;
    }
    let convert = |n| ty.convert(Numeric::Int(n), Rounding::Exact);
    Ok((convert(q)?, convert(r)?))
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

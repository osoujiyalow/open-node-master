//! Decimal text keeps integer payloads intact across JSON and JavaScript.
use crate::{Tensor, Type, Value};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Rounding {
    #[default]
    Exact,
    NearestEven,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scalar {
    pub dtype: Kind,
    pub value: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vector {
    pub dtype: Kind,
    pub values: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum Numeric {
    Int(i128),
    Float(f64),
}
type Result<T> = std::result::Result<T, &'static str>;
use Kind::*;
impl Kind {
    pub fn scalar(self) -> Type {
        if self == F64 {
            Type::Number
        } else {
            Type::Scalar(self)
        }
    }
    pub fn is_integer(self) -> bool {
        self.integer_width().is_some()
    }
    pub fn integer_width(self) -> Option<u8> {
        match self {
            I8 | U8 => Some(8),
            I16 | U16 => Some(16),
            I32 | U32 => Some(32),
            I64 | U64 => Some(64),
            F32 | F64 => None,
        }
    }
    pub fn unsigned_width(self) -> Option<u32> {
        match self {
            U8 | U16 | U32 | U64 => self.integer_width().map(u32::from),
            _ => None,
        }
    }
    pub(crate) fn check_fixed_bits(self, fraction_bits: u8) -> Result<()> {
        if fraction_bits >= self.integer_width().ok_or("TYPE")? {
            return Err("FIXED_BITS");
        }
        Ok(())
    }
    fn bounds(self) -> Option<(i128, i128)> {
        let width = self.integer_width()?;
        let signed = self.unsigned_width().is_none();
        let top = 1i128 << (width - u8::from(signed));
        Some((if signed { -top } else { 0 }, top - 1))
    }
    pub(crate) fn fits(self, source: Self) -> bool {
        if self == source || (self == F64 && source == F32) {
            return true;
        }
        let Some((lo, hi)) = source.bounds() else {
            return false;
        };
        let limit = 1i128 << if self == F32 { 24 } else { 53 };
        let (a, b) = self.bounds().unwrap_or((-limit, limit));
        lo >= a && hi <= b
    }
    fn common_for(sources: &[Self], division: bool) -> Result<Self> {
        [I8, U8, I16, U16, I32, U32, I64, U64, F32, F64]
            .into_iter()
            .find(|k| (!division || *k == F64) && sources.iter().all(|&source| k.fits(source)))
            .ok_or("PROMOTION")
    }
    pub fn common(self, other: Self, division: bool) -> Result<Self> {
        Self::common_for(&[self, other], division)
    }
    /// Check all three original types together. For example, promoting i16 and
    /// u16 first would introduce i32 and needlessly widen an f32 bound to f64.
    pub fn common_three(self, b: Self, c: Self) -> Result<Self> {
        Self::common_for(&[self, b, c], false)
    }
    pub fn parse(self, text: &str) -> Result<Numeric> {
        if let Some((lo, hi)) = self.bounds() {
            let x = text.parse::<i128>().map_err(|_| "NUM_RANGE")?;
            if !(lo..=hi).contains(&x) {
                return Err("NUM_RANGE");
            }
            return Ok(Numeric::Int(x));
        }
        let x = if self == F32 {
            text.parse::<f32>().map(f64::from)
        } else {
            text.parse::<f64>()
        }
        .map_err(|_| "NUM_RANGE")?;
        if x.is_finite() {
            Ok(Numeric::Float(x))
        } else {
            Err("NON_FINITE")
        }
    }
    pub fn convert(self, x: Numeric, round: Rounding) -> Result<Value> {
        let exact = round == Rounding::Exact;
        let value = if let Some((lo, hi)) = self.bounds() {
            let n = match x {
                Numeric::Int(n) => n,
                Numeric::Float(f) => {
                    if !f.is_finite() {
                        return Err("NON_FINITE");
                    }
                    if exact && f.fract() != 0.0 {
                        return Err("INEXACT");
                    }
                    f.round_ties_even() as i128
                }
            };
            if !(lo..=hi).contains(&n) {
                return Err("NUM_RANGE");
            }
            n.to_string()
        } else {
            let f = match x {
                Numeric::Int(i) if self == F32 => f64::from(i as f32),
                Numeric::Int(i) => i as f64,
                Numeric::Float(f) if self == F32 => f64::from(f as f32),
                Numeric::Float(f) => f,
            };
            if !f.is_finite() {
                return Err("NON_FINITE");
            }
            if exact
                && match x {
                    Numeric::Int(i) => f as i128 != i,
                    Numeric::Float(n) => n != f,
                }
            {
                return Err("INEXACT");
            }
            if self == F64 {
                return Ok(Value::Number(f));
            }
            (f as f32).to_string()
        };
        Ok(Value::Typed(Scalar { dtype: self, value }))
    }
}
impl Type {
    pub fn numeric(self) -> Result<Kind> {
        match self {
            Self::Number => Ok(F64),
            Self::Scalar(k) => Ok(k),
            _ => Err("TYPE"),
        }
    }
}

/// Validate the configured width before allocating the displayed bit string.
pub fn check_bit_width(width: u32) -> Result<usize> {
    match width {
        0 => Err("BIT_WIDTH"),
        1..=1_000_000 => usize::try_from(width).map_err(|_| "LIMIT"),
        _ => Err("LIMIT"),
    }
}

/// Format raw / 2^fraction_bits without passing through floating point.
/// Long division terminates in at most fraction_bits digits. The remainder
/// is always below 2^63, so multiplying by ten fits safely in u128.
pub fn fixed_decimal(dtype: Kind, fraction_bits: u8, raw: &str) -> Result<String> {
    dtype.check_fixed_bits(fraction_bits)?;
    let Numeric::Int(n) = dtype.parse(raw)? else {
        return Err("TYPE");
    };
    let scale = 1_u128 << fraction_bits;
    let magnitude = n.unsigned_abs();
    let mut result = String::with_capacity(20 + 1 + usize::from(fraction_bits));
    if n < 0 {
        result.push('-');
    }
    result.push_str(&(magnitude / scale).to_string());
    let mut remainder = magnitude % scale;
    if remainder != 0 {
        result.push('.');
        while remainder != 0 {
            remainder *= 10;
            result.push(char::from(b'0' + (remainder / scale) as u8));
            remainder %= scale;
        }
    }
    Ok(result)
}

/// Parse at the component precision before widening. Only the runtime
/// complex API permits explicit non-finites; overflow is still an error.
pub fn complex_component(dtype: Kind, value: &str) -> Result<f64> {
    if dtype.is_integer() {
        return Err("TYPE");
    }
    match value {
        "NaN" => Ok(f64::NAN),
        "inf" => Ok(f64::INFINITY),
        "-inf" => Ok(f64::NEG_INFINITY),
        _ => match dtype.parse(value) {
            Ok(Numeric::Float(f)) => Ok(f),
            _ => Err("NUM_RANGE"),
        },
    }
}

/// Accept a simulation checkpoint only for the exact method and version.
/// Use a canonical decimal string so JavaScript never rounds a 64-bit state.
pub fn check_rng_state(method: &str, version: u32, state: &str) -> Result<u64> {
    if method != crate::RNG_METHOD
        || version != crate::RNG_VERSION
        || state.starts_with('+')
        || (state.starts_with('0') && state != "0")
    {
        return Err("RNG_STATE");
    }
    state.parse().map_err(|_| "RNG_STATE")
}

/// ARR-018 channel counts are positive canonical decimal strings. Check the
/// resource bound before narrowing to usize so WASM and native agree.
pub fn channel_count(text: &str) -> Result<usize> {
    if text.starts_with('0') {
        return Err("CHANNEL_COUNT");
    }
    let count = tensor_length(text).map_err(|_| "CHANNEL_COUNT")?;
    if count > 1024 {
        return Err("LIMIT");
    }
    Ok(count as usize)
}

/// Shape dimensions and explicit slice counts share an unsigned decimal syntax.
pub fn tensor_length(text: &str) -> Result<u64> {
    if text.starts_with('+') {
        return Err("SHAPE");
    }
    text.parse().map_err(|_| "SHAPE")
}

/// Validate every axis even when the shape is empty. Overflow of a prefix
/// does not imply overflow of the final product if a later dimension is zero.
pub fn tensor_size(shape: &[String]) -> Result<u64> {
    if shape.is_empty() {
        return Err("SHAPE");
    }
    let mut size = Some(1_u64);
    for axis in shape {
        let length = tensor_length(axis)?;
        size = if length == 0 {
            Some(0)
        } else {
            size.and_then(|n| n.checked_mul(length))
        };
    }
    size.ok_or("SHAPE")
}

/// Validate shape and capacity before copying a boolean tensor literal.
pub fn check_bool_tensor(shape: &[String], values: &[bool]) -> Result<()> {
    let size = tensor_size(shape)?;
    if size > 1_000_000 || values.len() > 1_000_000 {
        return Err("LIMIT");
    }
    if size != values.len() as u64 {
        return Err("SHAPE");
    }
    Ok(())
}

/// Parsing is independent of runtime axis bounds, including negative indices.
pub fn tensor_index(text: &str) -> Result<i64> {
    if text.starts_with('+') {
        return Err("INDEX");
    }
    text.parse().map_err(|_| "INDEX")
}

// Runtime set membership uses binary search. Validate strict numeric order
// and canonical integer spelling before accepting externally supplied state.
fn check_integer_set(set: &Vector) -> Result<()> {
    if !set.dtype.is_integer() {
        return Err("TYPE");
    }
    if set.values.len() > 1_000_000 {
        return Err("LIMIT");
    }
    let mut previous = None;
    for raw in &set.values {
        let Numeric::Int(value) = set.dtype.parse(raw)? else {
            return Err("TYPE");
        };
        if raw.starts_with('+')
            || raw.starts_with("-0")
            || (raw.starts_with('0') && raw.len() > 1)
            || previous.is_some_and(|prior| prior >= value)
        {
            return Err("SET_INVALID");
        }
        previous = Some(value);
    }
    Ok(())
}

impl Value {
    pub fn numeric(&self) -> Result<Numeric> {
        match self {
            Self::Number(f) if f.is_finite() => Ok(Numeric::Float(*f)),
            Self::Number(_) => Err("NON_FINITE"),
            Self::Typed(x) => x.dtype.parse(&x.value),
            _ => Err("TYPE"),
        }
    }
    pub fn check_typed(&self) -> Result<()> {
        match self {
            Self::Typed(x) => {
                x.dtype.parse(&x.value)?;
            }
            Self::BoolTensor { shape, values } => check_bool_tensor(shape, values)?,
            Self::RngState {
                method,
                version,
                state,
            } => {
                check_rng_state(method, *version, state)?;
            }
            Self::Fixed {
                dtype,
                fraction_bits,
                raw,
                decimal,
            } => {
                if fixed_decimal(*dtype, *fraction_bits, raw)? != *decimal {
                    return Err("NUM_RANGE");
                }
            }
            Self::BitSet { width, bits } => {
                if bits.len() != check_bit_width(*width)? {
                    return Err("BIT_WIDTH");
                }
                if !bits.bytes().all(|byte| matches!(byte, b'0' | b'1')) {
                    return Err("BIT_RANGE");
                }
            }
            Self::Path {
                text,
                style,
                absolute,
            } => {
                if style.is_absolute(text)? != *absolute {
                    return Err("PATH_INVALID");
                }
            }
            Self::Timestamp { seconds, nanos } => {
                let value = seconds.parse::<i64>().map_err(|_| "TIME_RANGE")?;
                if value.to_string() != *seconds {
                    return Err("TIME_RANGE");
                }
                if *nanos >= 1_000_000_000 {
                    return Err("WAVE_CONFIG");
                }
            }
            Self::Bytes { bytes } if bytes.len() > 1_000_000 => return Err("LIMIT"),
            Self::Set { set } => check_integer_set(set)?,
            Self::BoolSet { bool_set }
                if !matches!(bool_set.as_slice(), [] | [_] | [false, true]) =>
            {
                return Err("SET_INVALID");
            }
            Self::Complex {
                dtype,
                real,
                imaginary,
            } => {
                complex_component(*dtype, real)?;
                complex_component(*dtype, imaginary)?;
            }
            Self::IndexOption { index: Some(text) } => {
                tensor_length(text).map_err(|_| "INDEX")?;
            }
            Self::Vector(v) | Self::Tensor(Tensor { data: v, .. }) => {
                if let Self::Tensor(t) = self {
                    if tensor_size(&t.shape)? != v.values.len() as u64 {
                        return Err("SHAPE");
                    }
                }
                if v.values.len() > 1_000_000 {
                    return Err("LIMIT");
                }
                for s in &v.values {
                    v.dtype.parse(s)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod set_tests {
    use super::*;

    #[test]
    fn stored_sets_require_canonical_strict_numeric_order() {
        let check = |dtype, input: &[&str]| {
            Value::Set {
                set: Vector {
                    dtype,
                    values: input.iter().map(|s| s.to_string()).collect(),
                },
            }
            .check_typed()
        };
        assert_eq!(check(U64, &[]), Ok(()));
        assert_eq!(check(I8, &["-10", "-2", "0", "10"]), Ok(()));
        assert_eq!(check(U64, &["2", "10", "18446744073709551615"]), Ok(()));
        for input in [
            &["01"][..],
            &["+1"],
            &["-0"],
            &["-01"],
            &["2", "2"],
            &["10", "2"],
        ] {
            assert_eq!(check(I8, input), Err("SET_INVALID"));
        }
        assert_eq!(check(U8, &["256"]), Err("NUM_RANGE"));
        assert_eq!(check(F64, &[]), Err("TYPE"));
    }

    #[test]
    fn stored_boolean_sets_have_only_four_valid_forms() {
        let check = |bool_set| Value::BoolSet { bool_set }.check_typed();
        for valid in [vec![], vec![false], vec![true], vec![false, true]] {
            assert_eq!(check(valid), Ok(()));
        }
        for invalid in [
            vec![true, false],
            vec![false, false],
            vec![true, true],
            vec![false, true, true],
        ] {
            assert_eq!(check(invalid), Err("SET_INVALID"));
        }
    }
}

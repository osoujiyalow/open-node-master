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
        self.bounds().is_some()
    }
    pub fn unsigned_width(self) -> Option<u32> {
        match self {
            U8 => Some(u8::BITS),
            U16 => Some(u16::BITS),
            U32 => Some(u32::BITS),
            U64 => Some(u64::BITS),
            _ => None,
        }
    }
    fn bounds(self) -> Option<(i128, i128)> {
        let (signed, width) = match self {
            I8 => (true, 8),
            I16 => (true, 16),
            I32 => (true, 32),
            I64 => (true, 64),
            U8 => (false, 8),
            U16 => (false, 16),
            U32 => (false, 32),
            U64 => (false, 64),
            F32 | F64 => return None,
        };
        let top = 1i128 << (width - i32::from(signed));
        Some((if signed { -top } else { 0 }, top - 1))
    }
    fn fits(self, source: Self) -> bool {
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

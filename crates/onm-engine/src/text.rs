//! Checked scalar and byte offsets. The two representations only cross
//! through explicit UTF-8 conversions. No normalization, BOM or terminator.
use onm_core::{Diagnostic, Kind, Numeric, Scalar, Value, Vector};

type Result<T> = std::result::Result<T, &'static str>;

pub(super) fn length(n: usize) -> Value {
    Value::Typed(Scalar {
        dtype: Kind::U64,
        value: n.to_string(),
    })
}

// Use the same integer grammar as typed constants, including signed zero.
// Never round-trip an index or byte through f64.
fn integer(value: &str, kind: Kind) -> Result<i128> {
    match kind.parse(value)? {
        Numeric::Int(n) => Ok(n),
        Numeric::Float(_) => Err("TYPE"),
    }
}

fn position(v: &Value) -> Result<usize> {
    let Value::Typed(Scalar {
        dtype: Kind::U64,
        value,
    }) = v
    else {
        return Err("TYPE");
    };
    usize::try_from(integer(value, Kind::U64)?).map_err(|_| "INDEX")
}

// One past the last scalar is a valid start for both slicing and search.
fn offset(s: &str, i: usize) -> Result<usize> {
    if i > s.len() {
        return Err("INDEX");
    }
    s.char_indices()
        .map(|(k, _)| k)
        .chain(std::iter::once(s.len()))
        .nth(i)
        .ok_or("INDEX")
}

pub(super) fn find(s: &str, needle: &str, start: &Value) -> Result<Value> {
    if needle.is_empty() {
        return Err("EMPTY_NEEDLE");
    }
    let from = position(start)?;
    let tail = &s[offset(s, from)?..];
    // str::find uses literal UTF-8 bytes. Convert just the prefix of the
    // first match back to scalar units, without allocating a character array.
    let index = tail
        .find(needle)
        .map(|byte| (from + tail[..byte].chars().count()).to_string());
    Ok(Value::IndexOption { index })
}

pub(super) fn text_slice<'a>(s: &'a str, start: &Value, count: &Value) -> Result<&'a str> {
    let tail = &s[offset(s, position(start)?)?..];
    Ok(&tail[..offset(tail, position(count)?)?])
}

pub(super) fn byte_slice<'a>(v: &'a Vector, start: &Value, count: &Value) -> Result<&'a [String]> {
    if v.dtype != Kind::U8 {
        return Err("TYPE");
    }
    let from = position(start)?;
    let end = from.checked_add(position(count)?).ok_or("INDEX")?;
    v.values.get(from..end).ok_or("INDEX")
}

pub(super) fn decode(v: &Vector, id: &str) -> std::result::Result<Value, Diagnostic> {
    if v.dtype != Kind::U8 {
        return Err(Diagnostic::new("TYPE", id));
    }
    let mut bytes = Vec::with_capacity(v.values.len());
    for value in &v.values {
        // Kind::U8 validates 0..=255 before narrowing.
        bytes.push(integer(value, Kind::U8).map_err(|code| Diagnostic::new(code, id))? as u8);
    }
    String::from_utf8(bytes).map(Value::Text).map_err(|error| {
        let offset = error.utf8_error().valid_up_to();
        Diagnostic::new("UTF8", &format!("{id} byte={offset}"))
    })
}

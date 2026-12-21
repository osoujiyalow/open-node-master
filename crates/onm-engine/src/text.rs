//! Checked scalar and byte offsets. The two representations only cross
//! through explicit UTF-8 conversions. No normalization, BOM or terminator.
use crate::eval::MAX_TEXT_BYTES;
use onm_core::{CaseDirection, Diagnostic, Kind, Numeric, Scalar, TrimEdge, Value, Vector};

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

pub(super) fn trim<'a>(s: &'a str, edge: &TrimEdge) -> &'a str {
    match edge {
        TrimEdge::Start => s.trim_start(),
        TrimEdge::End => s.trim_end(),
        TrimEdge::Both => s.trim(),
    }
}

// Count output bytes without building a temporary string. Unicode default
// lowercase maps Σ contextually to σ or ς; both occupy two UTF-8 bytes.
pub(super) fn case_size(s: &str, direction: &CaseDirection) -> Result<usize> {
    if s.len() > MAX_TEXT_BYTES {
        return Err("LIMIT");
    }
    if s.is_ascii() {
        return Ok(s.len());
    }
    let mut bytes = 0;
    for c in s.chars() {
        bytes += match direction {
            CaseDirection::Upper => c.to_uppercase().map(char::len_utf8).sum::<usize>(),
            CaseDirection::Lower => c.to_lowercase().map(char::len_utf8).sum::<usize>(),
        };
        if bytes > MAX_TEXT_BYTES {
            return Err("LIMIT");
        }
    }
    Ok(bytes)
}

pub(super) fn change_case(s: &str, direction: &CaseDirection) -> Result<Value> {
    let bytes = case_size(s, direction)?;
    // Use the full string for contextual Unicode mappings.
    let output = match direction {
        CaseDirection::Upper => s.to_uppercase(),
        CaseDirection::Lower => s.to_lowercase(),
    };
    debug_assert_eq!(output.len(), bytes);
    Ok(Value::Text(output))
}

fn replace_plan(s: &str, needle: &str, replacement: &str) -> Result<(usize, usize)> {
    if needle.is_empty() {
        return Err("EMPTY_NEEDLE");
    }
    if [s, needle, replacement]
        .iter()
        .any(|x| x.len() > MAX_TEXT_BYTES)
    {
        return Err("LIMIT");
    }
    // Matches are nonoverlapping, so removed bytes never exceed s.len().
    let count = s.matches(needle).count();
    let kept = s.len() - count * needle.len();
    if count != 0 && replacement.len() > (MAX_TEXT_BYTES - kept) / count {
        return Err("LIMIT");
    }
    Ok((kept + count * replacement.len(), count))
}

pub(super) fn replace_allocation(s: &str, needle: &str, replacement: &str) -> usize {
    match replace_plan(s, needle, replacement) {
        Ok((bytes, count)) => {
            let digits = 1 + count.checked_ilog10().unwrap_or(0) as usize;
            bytes + digits + onm_core::COUNT_PORT.len()
        }
        Err("LIMIT") => crate::BYTE_BUDGET + 1,
        Err(_) => 0,
    }
}

pub(super) fn replace(s: &str, needle: &str, replacement: &str) -> Result<(Value, Value)> {
    let (bytes, count) = replace_plan(s, needle, replacement)?;
    let mut output = String::with_capacity(bytes);
    let mut cursor = 0;
    for (pos, matched) in s.match_indices(needle) {
        output.push_str(&s[cursor..pos]);
        output.push_str(replacement);
        cursor = pos + matched.len();
    }
    output.push_str(&s[cursor..]);
    Ok((Value::Text(output), length(count)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_case_size_matches_contextual_mapping() {
        for (input, expected) in [
            ("ΟΣ", "ος"),
            ("ΟΣΑ", "οσα"),
            ("Σ", "σ"),
            ("İΣ\u{301}", "i\u{307}ς\u{301}"),
        ] {
            assert_eq!(case_size(input, &CaseDirection::Lower), Ok(expected.len()));
            assert_eq!(
                change_case(input, &CaseDirection::Lower),
                Ok(Value::Text(expected.into()))
            );
        }
    }

    #[test]
    fn reject_expansion_before_building_any_result() {
        let repeated = "a".repeat(100_000);
        assert_eq!(replace_plan(&repeated, "a", &repeated), Err("LIMIT"));
        assert_eq!(
            replace_plan(&repeated, "b", &repeated),
            Ok((repeated.len(), 0))
        );
    }
}

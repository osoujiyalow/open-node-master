//! PERF-008. Return the comparison as data, including on mismatches.
use onm_core::{Diagnostic, parse_unique_json, regression::compare};
use serde::Deserialize;
use serde_json::value::RawValue;

// Reject nonzero literals which the binary64 parser would silently turn
// into zero. A literal signed zero remains valid.
fn number(raw: &RawValue) -> Result<f64, Diagnostic> {
    let text = raw.get();
    let invalid = || Diagnostic::new("JSON", "regression");
    let value = text.parse::<f64>().map_err(|_| invalid())?;
    let mantissa = text.split(['e', 'E']).next().unwrap_or_default();
    if !value.is_finite() || (value == 0. && mantissa.bytes().any(|b| matches!(b, b'1'..=b'9'))) {
        return Err(invalid());
    }
    Ok(value)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request<'a> {
    #[serde(borrow)]
    reference: Vec<&'a RawValue>,
    measured: Vec<&'a RawValue>,
    absolute: &'a RawValue,
    relative: &'a RawValue,
}

pub(super) fn run(bytes: &[u8]) -> Result<(), Diagnostic> {
    let bad = || Diagnostic::new("JSON", "regression");
    let limit = || Diagnostic::new("LIMIT", "regression");
    if bytes.len() > 1048576 {
        return Err(limit());
    }
    let raw = parse_unique_json(bytes).map_err(|_| bad())?;
    if !raw.is_object() {
        return Err(bad());
    }
    drop(raw);
    let req: Request = serde_json::from_slice(bytes).map_err(|_| bad())?;
    if req.reference.len().max(req.measured.len()) > 50000 {
        return Err(limit());
    }
    let samples = |values: Vec<&RawValue>| {
        values
            .into_iter()
            .map(number)
            .collect::<Result<Vec<_>, _>>()
    };
    let comparison = compare(
        &samples(req.reference)?,
        &samples(req.measured)?,
        number(req.absolute)?,
        number(req.relative)?,
    )?;
    let result = serde_json::to_string(&comparison).map_err(|_| bad())?;
    if result.len() > super::LIMIT {
        return Err(limit());
    }
    println!("{result}");
    Ok(())
}

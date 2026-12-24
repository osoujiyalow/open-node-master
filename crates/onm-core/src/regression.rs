//! PERF-008. Compare measurements against a reference-relative tolerance.
use crate::Diagnostic;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Comparison {
    pub passed: bool,
    pub differences: Vec<Difference>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Difference {
    pub index: usize,
    pub reason: Reason,
    pub reference: Option<f64>,
    pub measured: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    MissingReference,
    MissingMeasurement,
    NonFinite,
    Tolerance,
}

fn within(reference: f64, measured: f64, absolute: f64, relative: f64) -> bool {
    if relative == 1.0 && reference.is_sign_negative() != measured.is_sign_negative() {
        // Cancel the reference before adding a much smaller measurement.
        return measured.abs() <= absolute;
    }
    let distance = (measured - reference).abs();
    if distance.is_subnormal() {
        // Preserve relative precision below the normal range.
        const SCALE: f64 = (1u64 << 54) as f64;
        return distance * SCALE <= absolute * SCALE + relative * (reference.abs() * SCALE);
    }
    if relative == 0.
        && distance == absolute
        && reference.is_sign_negative() != measured.is_sign_negative()
    {
        // A tiny addend of the opposite sign can disappear at the boundary.
        let bigger = reference.abs().max(measured.abs());
        let smaller = reference.abs().min(measured.abs());
        return smaller <= absolute - bigger;
    }
    let limit = absolute + relative * reference.abs();
    if distance.is_finite() || limit.is_finite() {
        return distance <= limit;
    }
    // Opposite large finite operands can overflow the subtraction while the
    // tolerance also overflows. Halve before the operations: the distance now
    // fits, and a still-infinite bound is necessarily sufficient.
    (measured * 0.5 - reference * 0.5).abs() <= absolute * 0.5 + relative * (reference.abs() * 0.5)
}

/// Return only failures, in zero-based sequence order. Missing and non-finite
/// values are represented by None; the reason distinguishes them in JSON.
pub fn compare(
    reference: &[f64],
    measured: &[f64],
    absolute: f64,
    relative: f64,
) -> Result<Comparison, Diagnostic> {
    for (name, tolerance) in [("absolute", absolute), ("relative", relative)] {
        if !tolerance.is_finite() || tolerance < 0.0 {
            return Err(Diagnostic::new("ARGUMENT", name));
        }
    }
    let mut differences = Vec::new();
    for index in 0..reference.len().max(measured.len()) {
        let reference = reference.get(index).copied();
        let measured = measured.get(index).copied();
        let reason = match (reference, measured) {
            (None, _) => Reason::MissingReference,
            (_, None) => Reason::MissingMeasurement,
            (Some(r), Some(m)) if !r.is_finite() || !m.is_finite() => Reason::NonFinite,
            (Some(r), Some(m)) if within(r, m, absolute, relative) => continue,
            _ => Reason::Tolerance,
        };
        differences.push(Difference {
            index,
            reason,
            reference: reference.filter(|x| x.is_finite()),
            measured: measured.filter(|x| x.is_finite()),
        });
    }
    Ok(Comparison {
        passed: differences.is_empty(),
        differences,
    })
}

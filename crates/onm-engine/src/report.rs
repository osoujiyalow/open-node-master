//! PERF-009. Aggregate measurements and test outcomes by exact run ID.
use crate::statistics::mean;
use onm_core::Diagnostic;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub run_id: String,
    pub metric: String,
    pub unit: String,
    pub samples: Vec<Option<f64>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestResult {
    pub run_id: String,
    pub name: String,
    pub passed: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunReport {
    pub run_id: String,
    pub measurements: Vec<Measurement>,
    pub tests: Vec<TestResult>,
    /// None means the run has no test results.
    pub passed: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measurement {
    pub metric: String,
    pub unit: String,
    pub valid: usize,
    pub missing: usize,
    pub mean: Option<f64>,
}

#[derive(Default)]
struct Samples {
    values: Vec<f64>,
    missing: usize,
}

#[derive(Default)]
struct Run<'a> {
    measurements: BTreeMap<(&'a str, &'a str), Samples>,
    tests: BTreeMap<&'a str, &'a TestResult>,
}

fn required<'a>(text: &'a str, field: &str) -> Result<&'a str, Diagnostic> {
    if text.trim().is_empty() {
        return Err(Diagnostic::new("ARGUMENT", field));
    }
    Ok(text)
}

/// Pool samples before averaging so each valid observation has equal weight.
/// Preserve runs containing only tests, and metrics with no valid samples.
pub fn summarize(profiles: &[Profile], tests: &[TestResult]) -> Result<Vec<RunReport>, Diagnostic> {
    let mut runs: BTreeMap<&str, Run<'_>> = BTreeMap::new();
    for profile in profiles {
        let id = required(&profile.run_id, "run_id")?;
        let metric = required(&profile.metric, "metric")?;
        let unit = required(&profile.unit, "unit")?;
        let samples = runs
            .entry(id)
            .or_default()
            .measurements
            .entry((metric, unit))
            .or_default();
        for sample in &profile.samples {
            match sample {
                Some(value) => samples.values.push(*value),
                None => samples.missing += 1,
            }
        }
    }
    for test in tests {
        let id = required(&test.run_id, "run_id")?;
        let name = required(&test.name, "name")?;
        if runs
            .entry(id)
            .or_default()
            .tests
            .insert(name, test)
            .is_some()
        {
            return Err(Diagnostic::new("ARGUMENT", name));
        }
    }
    let mut reports = Vec::with_capacity(runs.len());
    for (id, run) in runs {
        let mut measurements = Vec::with_capacity(run.measurements.len());
        for ((metric, unit), samples) in run.measurements {
            let valid = samples.values.len();
            // The shared compensated mean also rejects non-finite samples.
            let average = if valid == 0 {
                None
            } else {
                Some(mean(&samples.values)?)
            };
            measurements.push(Measurement {
                metric: metric.to_owned(),
                unit: unit.to_owned(),
                valid,
                missing: samples.missing,
                mean: average,
            });
        }
        let tests: Vec<_> = run.tests.into_values().cloned().collect();
        let passed = (!tests.is_empty()).then(|| tests.iter().all(|test| test.passed));
        reports.push(RunReport {
            run_id: id.to_owned(),
            measurements,
            tests,
            passed,
        });
    }
    Ok(reports)
}

//! PERF-009. Aggregate supplied records only, without invoking test targets.
use onm_core::{Diagnostic, parse_unique_json};
use onm_engine::report::{Profile, TestResult, summarize};
use serde::Deserialize;
use serde_json::value::RawValue;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InputProfile<'a> {
    run_id: String,
    metric: String,
    unit: String,
    #[serde(borrow)]
    samples: Vec<Option<&'a RawValue>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request<'a> {
    #[serde(borrow)]
    profiles: Vec<InputProfile<'a>>,
    tests: Vec<TestResult>,
}

pub(super) fn run(bytes: &[u8]) -> Result<(), Diagnostic> {
    let bad = || Diagnostic::new("JSON", "report");
    let limit = || Diagnostic::new("LIMIT", "report");
    if bytes.len() > 1048576 {
        return Err(limit());
    }
    let raw = parse_unique_json(bytes).map_err(|_| bad())?;
    if !raw.is_object()
        || ["profiles", "tests"].iter().any(|key| {
            !raw[*key]
                .as_array()
                .is_some_and(|items| items.iter().all(serde_json::Value::is_object))
        })
    {
        return Err(bad());
    }
    drop(raw);
    let inputs: Request = serde_json::from_slice(bytes).map_err(|_| bad())?;
    let mut profiles = Vec::with_capacity(inputs.profiles.len());
    for p in inputs.profiles {
        let samples = p
            .samples
            .into_iter()
            .map(|v| {
                v.map(|s| onm_engine::statistics::parse_f64(s.get()))
                    .transpose()
            })
            .collect::<Result<Vec<_>, _>>()?;
        profiles.push(Profile {
            run_id: p.run_id,
            metric: p.metric,
            unit: p.unit,
            samples,
        });
    }
    let runs = summarize(&profiles, &inputs.tests)?;
    let json = serde_json::to_string(&runs).map_err(|_| bad())?;
    if json.len() > super::LIMIT {
        return Err(limit());
    }
    println!("{json}");
    Ok(())
}

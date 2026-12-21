//! Simulated waveform analysis. No device access or implicit time source.
use onm_core::Diagnostic;
use onm_engine::{
    spectrum::{Complex, fft, ifft},
    waveform::{Timestamp, Waveform},
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    seconds: String,
    nanos: u32,
    dt: f64,
    samples: Vec<Option<f64>>,
}

fn analyze(
    input: Input,
    transform: impl FnOnce(&[Complex]) -> Result<Vec<Complex>, Diagnostic>,
) -> Result<Value, Diagnostic> {
    if input.samples.len() > 4096 {
        return Err(Diagnostic::new("LIMIT", "samples"));
    }
    let seconds = input
        .seconds
        .parse()
        .map_err(|_| Diagnostic::new("TIME_RANGE", "seconds"))?;
    let wave = Waveform::new(
        Timestamp {
            seconds,
            nanos: input.nanos,
        },
        input.dt,
        input
            .samples
            .into_iter()
            .map(|x| x.unwrap_or(f64::NAN))
            .collect(),
    )?;
    let times = wave.relative_seconds()?;
    let absolute: Vec<_> = wave
        .absolute_times()?
        .into_iter()
        .map(|t| json!({"seconds":t.seconds.to_string(),"nanos":t.nanos}))
        .collect();
    let segments: Vec<_> = wave.segments().iter().map(|r| [r.start, r.end]).collect();
    let mut result = json!({"times":times,"absolute":absolute,"segments":segments,
        "bins":[],"inverse":[],"max_error":null,"issue":null});
    if wave.samples().is_empty() || wave.samples().iter().any(|v| !v.is_finite()) {
        result["issue"] = json!(if wave.samples().is_empty() {
            "FFT_EMPTY"
        } else {
            "NON_FINITE"
        });
        return Ok(result);
    }
    let samples: Vec<_> = wave
        .samples()
        .iter()
        .map(|&v| Complex::new(v, 0.))
        .collect();
    let bins = transform(&samples)?;
    let restored = ifft(&bins)?;
    let max_error = restored
        .iter()
        .zip(&samples)
        .map(|(a, b)| (a.re - b.re).hypot(a.im - b.im))
        .fold(0.0_f64, f64::max);
    if !max_error.is_finite() {
        return Err(Diagnostic::new("NON_FINITE", "max_error"));
    }
    let pairs = |items: &[Complex]| items.iter().map(|c| [c.re, c.im]).collect::<Vec<_>>();
    result["bins"] = json!(pairs(&bins));
    result["inverse"] = json!(pairs(&restored));
    result["max_error"] = json!(max_error);
    Ok(result)
}

pub fn run(reader: impl std::io::Read) -> Result<Value, Diagnostic> {
    // Bound allocations before parsing arrays. 4096 binary64 literals fit.
    const MAX_JSON: u64 = 256 * 1024;
    let bytes = super::read_limited(reader.take(MAX_JSON + 1), "signal")?;
    if bytes.len() as u64 > MAX_JSON {
        return Err(Diagnostic::new("LIMIT", "signal"));
    }
    let input = serde_json::from_slice(&bytes).map_err(|_| Diagnostic::new("JSON", "signal"))?;
    analyze(input, fft)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_before_transform_and_keep_gaps() {
        for (dt, values) in [
            (0.0, vec![Some(2.)]),
            (0.5, vec![Some(1.), None, Some(3.)]),
            (1., vec![]),
        ] {
            let input = Input {
                seconds: "10".into(),
                nanos: 0,
                dt,
                samples: values,
            };
            let result = analyze(input, |_| panic!("unexpected transform"));
            if dt == 0. {
                assert!(result.is_err());
            } else if dt == 0.5 {
                let result = result.unwrap();
                assert_eq!(result["segments"], json!([[0, 1], [2, 3]]));
                assert_eq!(result["absolute"][2]["seconds"], "11");
                assert_eq!(result["issue"], "NON_FINITE");
            } else {
                assert_eq!(result.unwrap()["issue"], "FFT_EMPTY");
            }
        }
    }

    #[test]
    fn scenario_eight() {
        let bytes = br#"{"seconds":"1700000000","nanos":999999999,"dt":0.25,"samples":[0,1,0,-1]}"#;
        let result = run(&bytes[..]).unwrap();
        assert_eq!(result["times"], json!([0., 0.25, 0.5, 0.75]));
        assert!(result["max_error"].as_f64().unwrap() <= 1e-12);
        assert_eq!(
            result["absolute"][1],
            json!({"seconds":"1700000001","nanos":249999999})
        );
    }
}

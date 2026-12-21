//! Virtual acquisition only. All timestamps and image payloads come from JSON.
use onm_core::Diagnostic;
use onm_sdk::synchronized;
use serde_json::Value;

pub fn simulate(bytes: &[u8]) -> Result<(String, Option<Diagnostic>), Diagnostic> {
    if bytes.len() > 512 * 1024 {
        return Err(Diagnostic::new("LIMIT", "synchronized"));
    }
    let raw =
        onm_core::parse_unique_json(bytes).map_err(|_| Diagnostic::new("JSON", "synchronized"))?;
    let scenario =
        serde_json::from_value(raw).map_err(|_| Diagnostic::new("DAQ", "synchronized"))?;
    let report = synchronized::run(scenario)?;
    let json_error = || Diagnostic::new("JSON", "synchronized");
    let mut data = serde_json::to_value(report).map_err(|_| json_error())?;
    // Keep sequence numbers lossless across the JS boundary.
    for commit in data["commits"].as_array_mut().ok_or_else(json_error)? {
        for pointer in ["/number", "/sequence/missing"] {
            if let Some(slot) = commit.pointer_mut(pointer) {
                if let Some(number) = slot.as_u64() {
                    *slot = Value::String(number.to_string());
                }
            }
        }
    }
    let failure = data["primary"]["code"].as_str().map(|code| {
        let stable = match code {
            "TIMEOUT" => "TIMEOUT",
            "IO" => "IO",
            "CANCELLED" => "CANCELLED",
            "LIMIT" => "LIMIT",
            _ => "DAQ",
        };
        Diagnostic::new(
            stable,
            data["primary"]["node"].as_str().unwrap_or("synchronized"),
        )
    });
    let json = serde_json::to_string(&data).map_err(|_| json_error())?;
    if json.len() > super::LIMIT {
        return Err(Diagnostic::new("LIMIT", "synchronized"));
    }
    Ok((json, failure))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_sync_plans_record_their_actual_outcomes() {
        for (data, commits, primary) in [
            (
                &include_bytes!("../../../examples/sync/paired.json")[..],
                1,
                None,
            ),
            (
                &include_bytes!("../../../examples/sync/retrigger.json")[..],
                2,
                None,
            ),
            (
                &include_bytes!("../../../examples/sync/cancelled.json")[..],
                0,
                Some("CANCELLED"),
            ),
            (
                &include_bytes!("../../../examples/sync/missing.json")[..],
                0,
                Some("TIMEOUT"),
            ),
            (
                &include_bytes!("../../../examples/sync/timeout.json")[..],
                0,
                Some("TIMEOUT"),
            ),
        ] {
            let (out, err) = simulate(data).unwrap();
            assert_eq!(err.map(|e| e.code), primary);
            let value: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(value["commits"].as_array().unwrap().len(), commits);
            assert_eq!(value["released"], true);
            assert_eq!(value["stopped"], true);
        }
    }

    #[test]
    fn browser_frame_numbers_preserve_all_64_bits() {
        let src = include_str!("../../../examples/sync/paired.json")
            .replace("\"number\": 7", "\"number\": 18446744073709551615");
        let (out, err) = simulate(src.as_bytes()).unwrap();
        assert_eq!(err, None);
        let value: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["commits"][0]["number"], "18446744073709551615");
    }
}

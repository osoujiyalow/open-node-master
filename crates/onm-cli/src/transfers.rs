//! Replay prepares a schedule and counts without loading or executing a graph.
use super::LIMIT;
use onm_core::{
    Diagnostic,
    transfer::{TransferTrace, replay},
};

pub(super) fn schedule(bytes: &[u8], speed: &str) -> Result<(), Diagnostic> {
    let bad = || Diagnostic::new("JSON", "events");
    let raw = onm_core::parse_unique_json(bytes).map_err(|_| bad())?;
    if !raw.is_object()
        || !raw["events"].as_array().is_some_and(|events| {
            events
                .iter()
                .all(|e| e.get("graph").is_some_and(|g| g.is_null() || g.is_object()))
        })
    {
        return Err(bad());
    }
    let trace: TransferTrace = serde_json::from_value(raw).map_err(|_| bad())?;
    let speed = speed
        .parse()
        .map_err(|_| Diagnostic::new("ARGUMENT", "speed"))?;
    let result = replay(&trace, speed)?;
    let json = serde_json::to_string(&result).map_err(|_| bad())?;
    if json.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", "events"));
    }
    println!("{json}");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn missing_graph_cannot_be_assumed_main() {
        let input = br#"{"run_id":"a","incomplete":false,"events":[{"at_ns":0,"source":"x","target":"y","index":0,"frame":0}]}"#;
        assert_eq!(super::schedule(input, "1").unwrap_err().code, "JSON");
    }
}

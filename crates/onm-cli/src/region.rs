use onm_core::Diagnostic;
use onm_core::build_regions::{Region, select_region};
use std::collections::BTreeMap;

/// Resolve a path before opening any candidate graph.
pub(super) fn select(args: &[String]) -> Result<&str, Diagnostic> {
    let arg = || Diagnostic::new("ARGUMENT", "");
    let mut conditions = BTreeMap::new();
    let mut regions = Vec::new();
    let mut rest = args;
    while !rest.is_empty() {
        match rest {
            [flag, name, value, tail @ ..] if flag == "--define" => {
                let enabled = value.parse::<bool>().map_err(|_| arg())?;
                if name.trim().is_empty() || conditions.insert(name.clone(), enabled).is_some() {
                    return Err(arg());
                }
                rest = tail;
            }
            [flag, id, name, path, tail @ ..] if flag == "--region" => {
                if name.trim().is_empty() || path.trim().is_empty() {
                    return Err(arg());
                }
                regions.push(Region {
                    id: id.clone(),
                    condition: name.clone(),
                    value: path.as_str(),
                });
                rest = tail;
            }
            _ => return Err(arg()),
        }
    }

    select_region(&conditions, &regions)
        .map(|region| region.value)
        .map_err(|error| {
            Diagnostic::new(
                "REGION",
                &serde_json::json!({
                    "matched": error.matched,
                    "unknown": error.unknown,
                    "invalid": error.invalid,
                })
                .to_string(),
            )
        })
}

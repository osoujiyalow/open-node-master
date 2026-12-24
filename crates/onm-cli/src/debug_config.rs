//! DBG-012. A sidecar is scoped to the exact user and document IDs. The
//! editor resolves targets and checks expression syntax against its graph.
use onm_core::{Diagnostic, GraphRef, parse_unique_json};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Write;

const CONFIG_LIMIT: usize = 1024 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Config {
    version: u32,
    user: String,
    document: String,
    breaks: Vec<Breakpoint>,
    probes: Vec<Probe>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Breakpoint {
    graph: Option<GraphRef>,
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    condition: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    graph: Option<GraphRef>,
    id: String,
}

fn valid_targets<'a>(mut entries: impl Iterator<Item = (&'a Option<GraphRef>, &'a str)>) -> bool {
    let mut seen = BTreeSet::new();
    entries.all(|(graph, id)| {
        !id.trim().is_empty()
            && graph.as_ref().is_none_or(|g| !g.id.trim().is_empty())
            && seen.insert((graph, id))
    })
}

pub(super) fn validate(bytes: &[u8], user: &str, document: &str) -> Result<(), Diagnostic> {
    let limit = || Diagnostic::new("LIMIT", "debug_config");
    let malformed = || Diagnostic::new("JSON", "debug_config");
    let invalid = || Diagnostic::new("ARGUMENT", "debug_config");
    if bytes.len() > CONFIG_LIMIT {
        return Err(limit());
    }
    let raw = parse_unique_json(bytes).map_err(|_| malformed())?;
    // Serde accepts positional arrays for structs and treats missing Option
    // fields like null. Only an explicit graph:null denotes the main graph.
    if !raw.is_object() || raw["version"].as_u64() != Some(1) {
        return Err(malformed());
    }
    for kind in ["breaks", "probes"] {
        for entry in raw[kind].as_array().ok_or_else(malformed)? {
            if !entry
                .get("graph")
                .is_some_and(|g| g.is_null() || g.is_object())
                || entry.get("condition").is_some_and(|c| !c.is_string())
            {
                return Err(malformed());
            }
        }
    }
    let config: Config = serde_json::from_value(raw).map_err(|_| malformed())?;
    if [user, document, &config.user, &config.document]
        .iter()
        .any(|s| s.trim().is_empty())
    {
        return Err(invalid());
    }
    if config.user != user || config.document != document {
        return Err(Diagnostic::new("ARGUMENT", "identity"));
    }
    if !valid_targets(config.breaks.iter().map(|b| (&b.graph, b.id.as_str())))
        || !valid_targets(config.probes.iter().map(|p| (&p.graph, p.id.as_str())))
        || config
            .breaks
            .iter()
            .any(|b| b.condition.as_ref().is_some_and(|s| s.trim().is_empty()))
    {
        return Err(invalid());
    }
    let json = serde_json::to_string(&config).map_err(|_| malformed())?;
    if json.len() > CONFIG_LIMIT {
        return Err(limit());
    }
    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(json.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|_| Diagnostic::new("IO", "debug_config"))?;
    Ok(())
}

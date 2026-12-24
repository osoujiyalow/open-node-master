//! Compare documents without running or requiring complete wiring.
use onm_core::{Diagnostic, Project};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Serialize)]
struct Change<'a> {
    path: Vec<&'a str>,
    change: &'static str,
    before: Option<&'a Value>,
    after: Option<&'a Value>,
}

#[derive(Serialize)]
struct Comparison<'a> {
    semantic: Vec<Value>,
    layout: Vec<Change<'a>>,
}

// Group x and y together. Only descend through recognized editor maps,
// preserving arbitrary extension data and non-map shapes as opaque values.
fn layout<'a>(
    changes: &mut Vec<Change<'a>>,
    path: &mut Vec<&'a str>,
    before: Option<&'a Value>,
    after: Option<&'a Value>,
    depth: usize,
) -> Result<(), Diagnostic> {
    if before == after {
        return Ok(());
    }
    static EMPTY: std::sync::LazyLock<serde_json::Map<String, Value>> =
        std::sync::LazyLock::new(serde_json::Map::new);
    let maps = match (before, after) {
        (Some(Value::Object(a)), Some(Value::Object(b))) => Some((a, b)),
        (Some(Value::Object(a)), None) if !a.is_empty() => Some((a, &*EMPTY)),
        (None, Some(Value::Object(b))) if !b.is_empty() => Some((&*EMPTY, b)),
        _ => None,
    };
    if let (1.., Some((a, b))) = (depth, maps) {
        for key in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
            path.push(key);
            layout(changes, path, a.get(key), b.get(key), depth - 1)?;
            path.pop();
        }
        return Ok(());
    }
    if changes.len() >= 65536 {
        return Err(Diagnostic::new("LIMIT", "/layout"));
    }
    changes.push(Change {
        path: path.clone(),
        change: match (before, after) {
            (None, _) => "added",
            (_, None) => "removed",
            _ => "modified",
        },
        before,
        after,
    });
    Ok(())
}

pub(crate) fn run(old: &Project, new: &Project) -> Result<(), Diagnostic> {
    let semantic = super::semantic::compare(old, new)?;
    let mut changes = Vec::new();
    for key in old
        .layout
        .keys()
        .chain(new.layout.keys())
        .collect::<BTreeSet<_>>()
    {
        let depth = match key.as_str() {
            "onm3" | "wireRoutes" => 2,
            "annotations" => 1,
            _ => 0,
        };
        layout(
            &mut changes,
            &mut vec![key.as_str()],
            old.layout.get(key),
            new.layout.get(key),
            depth,
        )?;
    }
    // Bound repeated path prefixes before publishing any part of the diff.
    let mut bytes = Vec::new();
    serde_json::to_writer(
        Bounded(&mut bytes),
        &Comparison {
            semantic,
            layout: changes,
        },
    )
    .map_err(|_| Diagnostic::new("LIMIT", ""))?;
    bytes.push(b'\n');
    std::io::Write::write_all(&mut std::io::stdout().lock(), &bytes)
        .map_err(|_| Diagnostic::new("IO", ""))
}

struct Bounded<'a>(&'a mut Vec<u8>);
impl std::io::Write for Bounded<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.0.len() + buf.len() > 4 * super::LIMIT {
            return Err(std::io::Error::other("LIMIT"));
        }
        self.0.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// Keep both documents as raw UTF-8 until Project::read has checked duplicate keys.
pub(crate) fn worker(mut input: impl std::io::Read) -> Result<(), Diagnostic> {
    let mut header = [0; 4];
    input
        .read_exact(&mut header)
        .map_err(|_| Diagnostic::new("IO", ""))?;
    let size = u32::from_le_bytes(header) as usize;
    if size > super::LIMIT {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    let mut old = vec![0; size];
    input
        .read_exact(&mut old)
        .map_err(|_| Diagnostic::new("IO", ""))?;
    let new = super::read_limited(input, "")?;
    run(&Project::read(&old)?, &Project::read(&new)?)
}

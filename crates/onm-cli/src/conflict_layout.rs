//! Combine semantic conflicts with editor placement conflicts without writing a merge.
use onm_core::{Diagnostic, Project};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Serialize)]
#[serde(untagged)]
enum Conflict<'a> {
    Graph(Value),
    Layout {
        kind: &'static str,
        path: Vec<&'a str>,
    },
}

fn visit<'a>(
    versions: [Option<&'a Value>; 3],
    path: &mut Vec<&'a str>,
    out: &mut Vec<Conflict<'a>>,
) -> Result<(), Diagnostic> {
    let [base, local, external] = versions;
    let same = |a, b| super::diff::same_placement(path, a, b);
    if same(local, base) || same(external, base) || same(local, external) {
        return Ok(());
    }
    // Map wrappers can disappear with the last placement. Treat absent
    // wrappers as empty, but detect deletion of an edited node as one conflict.
    let wrapper = matches!(
        path.as_slice(),
        ["onm3" | "annotations" | "wireRoutes"] | ["onm3" | "wireRoutes", _]
    );
    let position =
        matches!(path.as_slice(), ["onm3", _, _]) && versions.iter().all(Option::is_some);
    if (wrapper || position) && versions.iter().flatten().all(|v| v.is_object()) {
        let maps = versions.map(|v| v.and_then(Value::as_object));
        let keys: BTreeSet<_> = maps.iter().flatten().flat_map(|m| m.keys()).collect();
        for key in keys {
            path.push(key);
            visit(maps.map(|m| m.and_then(|m| m.get(key))), path, out)?;
            path.pop();
        }
    } else {
        if out.len() >= 65_536 {
            return Err(Diagnostic::new("LIMIT", "/layout"));
        }
        out.push(Conflict::Layout {
            kind: "layout",
            path: path.clone(),
        });
    }
    Ok(())
}

pub(super) fn run(base: &Project, local: &Project, external: &Project) -> Result<(), Diagnostic> {
    let mut out: Vec<_> = super::conflicts::detect(base, local, external)?
        .into_iter()
        .map(Conflict::Graph)
        .collect();
    let versions = [base, local, external];
    for key in versions
        .iter()
        .flat_map(|p| p.layout.keys())
        .collect::<BTreeSet<_>>()
    {
        visit(
            versions.map(|p| p.layout.get(key)),
            &mut vec![key],
            &mut out,
        )?;
    }
    super::diff::write_report(&out)
}

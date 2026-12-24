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

// The last document is delimited by EOF. Check both lengths before allocating.
pub(super) fn worker(
    mut input: impl std::io::Read,
    lang: onm_core::i18n::Lang,
) -> Result<(), Diagnostic> {
    let mut header = [0; 8];
    input
        .read_exact(&mut header)
        .map_err(|_| Diagnostic::new("IO", ""))?;
    let [a, b, c, d, e, f, g, h] = header;
    let sizes = [
        u32::from_le_bytes([a, b, c, d]) as usize,
        u32::from_le_bytes([e, f, g, h]) as usize,
    ];
    if sizes.iter().any(|&size| size > super::LIMIT) {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    let mut read = |size: usize| {
        let mut bytes = vec![0; size];
        input
            .read_exact(&mut bytes)
            .map_err(|_| Diagnostic::new("IO", ""))?;
        Project::read(&bytes)
    };
    let sources = match lang {
        onm_core::i18n::Lang::Ja => ["基準版", "手元版", "外部版"],
        onm_core::i18n::Lang::En => ["Base", "Local", "External"],
    };
    let context = |i: usize| {
        move |mut err: Diagnostic| {
            err.node = format!("{} · {}", sources[i], err.node);
            err
        }
    };
    let base = read(sizes[0]).map_err(context(0))?;
    let local = read(sizes[1]).map_err(context(1))?;
    let external = super::read_limited(input, "")
        .and_then(|bytes| Project::read(&bytes))
        .map_err(context(2))?;
    run(&base, &local, &external)
}

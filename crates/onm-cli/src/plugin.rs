//! CLI and editor share a single parser and the same installation rules.
use onm_core::{Diagnostic, Project, Value, parse_unique_json};
use onm_sdk::{Package, Registry, pack};
use serde_json::{Value as Json, json};

type Result<T> = std::result::Result<T, Diagnostic>;
fn invalid() -> Diagnostic {
    Diagnostic::new("ARGUMENT", "plugin")
}
fn decode<T: serde::de::DeserializeOwned>(data: &Json) -> Result<T> {
    serde_json::from_value(data.clone()).map_err(|_| invalid())
}
fn package_bytes(p: &Package) -> Result<Vec<u8>> {
    let bytes = serde_json::to_vec(p).map_err(|_| invalid())?;
    Package::read(&bytes)?;
    Ok(bytes)
}
fn insert(pkg: &Package, base: &Project, args: &Json, allowed: bool) -> Result<Project> {
    if !allowed {
        return Err(Diagnostic::new("DENIED", "plugin"));
    }
    let mut registry = Registry::default();
    registry.register(pkg.clone(), true)?;
    registry.enable("current", &pkg.id, pkg.version, allowed)?;
    let values: Vec<Value> = decode(args)?;
    let project = registry.instantiate("current", &pkg.id, pkg.version, base, &values)?;
    if project.subgraphs.len() > 256
        || std::iter::once(&project.graph)
            .chain(project.subgraphs.iter().map(|d| &d.graph))
            .any(|g| {
                g.nodes.len() > 1024
                    || g.nodes
                        .iter()
                        .map(|n| n.inputs.len() + n.after.len())
                        .sum::<usize>()
                        > 4096
            })
    {
        return Err(Diagnostic::new("LIMIT", "plugin"));
    }
    crate::encode(&project)?;
    Ok(project)
}

fn editor(action: &str, payload: Json) -> Result<Json> {
    let field = |key: &str| payload[key].as_str().ok_or_else(invalid);
    let package = match action {
        "inspect" => Package::read(field("text")?.as_bytes())?,
        "pack" => pack(
            &decode(&payload["project"])?,
            &decode(&payload["entry"])?,
            field("id")?,
            decode(&payload["version"])?,
            field("ja")?,
            field("en")?,
        )?,
        "insert" => {
            Package::read(&serde_json::to_vec(&payload["package"]).map_err(|_| invalid())?)?
        }
        _ => return Err(invalid()),
    };
    package_bytes(&package)?;
    let mut result = json!({"signature":package.signature()?,"package":package});
    if action == "insert" {
        let base: Project = decode(&payload["project"])?;
        result["project"] = json!(insert(
            &package,
            &base,
            &payload["args"],
            payload["allow"] == true
        )?);
    }
    Ok(result)
}

pub fn worker(action: &str) -> Result<()> {
    let bytes = crate::read_limited(std::io::stdin(), "")?;
    let payload = parse_unique_json(&bytes).map_err(|_| invalid())?;
    println!("{}", editor(action, payload)?);
    Ok(())
}

#[cfg(not(target_os = "wasi"))]
mod native {
    use super::*;
    use onm_core::{Graph, GraphRef, Op, Subgraph};
    use std::{
        fs::File,
        time::{Duration, Instant},
    };
    fn bytes(path: &str) -> Result<Vec<u8>> {
        crate::read_limited(
            File::open(path).map_err(|_| Diagnostic::new("IO", path))?,
            path,
        )
    }
    fn inspect(p: &Package) -> Result<Json> {
        Ok(
            json!({"sdk":p.sdk,"id":p.id,"version":p.version,"ja":p.ja,"en":p.en,
        "permissions":p.permissions,"entry":p.entry,"signature":p.signature()?}),
        )
    }
    fn publish(p: Package, dest: &str) -> Result<Json> {
        let info = inspect(&p)?;
        crate::write_new(dest, &package_bytes(&p)?)?;
        Ok(info)
    }
    fn from_source(language: &str, path: &str) -> Result<(Project, GraphRef)> {
        let raw = bytes(path)?;
        let source = std::str::from_utf8(&raw).map_err(|_| Diagnostic::new("UTF8", path))?;
        let mut p = onm_convert::import(source, onm_convert::resolve(language)?)?;
        // The converter emits a typed call harness, or a single displayed expression.
        let entry = if let Some(key) = p.graph.nodes.iter().find_map(|n| match &n.op {
            Op::Call(k) => Some(k.clone()),
            _ => None,
        }) {
            let entry = p
                .subgraphs
                .iter()
                .find(|d| d.key() == key)
                .ok_or_else(invalid)?;
            for n in &entry.graph.nodes {
                if matches!(n.op, Op::Param { .. })
                    && matches!(
                        p.layout["converter"]["types"][&n.id].as_str(),
                        Some("i8" | "i32")
                    )
                {
                    return Err(Diagnostic::new("SOURCE_TYPE", &n.id));
                }
            }
            key
        } else {
            let index = p
                .graph
                .nodes
                .iter()
                .position(|n| n.op == Op::Display)
                .ok_or_else(invalid)?;
            let display = p.graph.nodes.remove(index);
            let def = Subgraph {
                id: "function".into(),
                version: 1,
                graph: std::mem::replace(&mut p.graph, Graph { nodes: vec![] }),
                output: display.inputs[0].clone(),
                exports: vec![],
                stop: None,
            };
            let key = def.key();
            p.subgraphs.push(def);
            key
        };
        Ok((p, entry))
    }
    fn args(text: &str) -> Result<Json> {
        if text.len() > 1024 * 1024 {
            return Err(Diagnostic::new("LIMIT", "args"));
        }
        parse_unique_json(text.as_bytes()).map_err(|_| invalid())
    }
    pub fn execute(rest: &[String]) -> Result<Json> {
        let words = rest.iter().map(String::as_str).collect::<Vec<_>>();
        let version = |s: &str| s.parse::<u32>().map_err(|_| invalid());
        match words.as_slice() {
            ["inspect", path] => inspect(&Package::read(&bytes(path)?)?),
            ["pack", path, entry, v, id, pv, ja, en, dest] => {
                let key = GraphRef {
                    id: entry.to_string(),
                    version: version(v)?,
                };
                publish(
                    pack(&crate::read_project(path)?, &key, id, version(pv)?, ja, en)?,
                    dest,
                )
            }
            ["build", language, path, id, pv, ja, en, dest] => {
                let (p, key) = from_source(language, path)?;
                publish(pack(&p, &key, id, version(pv)?, ja, en)?, dest)
            }
            ["insert", package, base, values, dest, "--allow-pure"] => {
                let pkg = Package::read(&bytes(package)?)?;
                let p = insert(&pkg, &crate::read_project(base)?, &args(values)?, true)?;
                let len = crate::write_new(dest, &crate::encode(&p)?)?;
                Ok(json!({"bytes":len,"id":pkg.id,"version":pkg.version}))
            }
            ["run", path, values, "--allow-pure"] => {
                let pkg = Package::read(&bytes(path)?)?;
                let base = Project {
                    schema_version: 2,
                    graph: Graph { nodes: vec![] },
                    subgraphs: vec![],
                    layout: Default::default(),
                };
                let p = insert(&pkg, &base, &args(values)?, true)?;
                let deadline = Instant::now() + Duration::from_secs(10);
                let report = onm_engine::debug_project(&p, &mut |_| {
                    if Instant::now() >= deadline {
                        Err(Diagnostic::new("TIMEOUT", "plugin"))
                    } else {
                        Ok(())
                    }
                })?;
                Ok(json!(report.outputs))
            }
            ["run" | "insert", ..] => Err(Diagnostic::new("DENIED", "plugin")),
            _ => Err(invalid()),
        }
    }
}
#[cfg(not(target_os = "wasi"))]
pub use native::execute;

//! Invoke a native recursive entry over the project's ordinary definitions.
//! Main graph nodes are neither evaluated nor granted any device authority.
use onm_core::{Diagnostic, GraphRef, Project, Value, parse_unique_json};
use onm_engine::{RecursiveDef, RecursiveLibrary};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    definitions: Vec<Definition>,
    entry: GraphRef,
    args: Vec<Value>,
    limit: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    key: GraphRef,
    guard: GraphRef,
    base: GraphRef,
    descend: GraphRef,
    target: GraphRef,
    combine: GraphRef,
}

fn parse(bytes: &[u8]) -> Result<Request, Diagnostic> {
    let invalid = || Diagnostic::new("JSON", "request");
    let raw = parse_unique_json(bytes).map_err(|_| invalid())?;
    // Serde also accepts positional tuples for structs. Require named role
    // references and reserve JSON arrays in arguments for numeric arrays.
    if !raw["entry"].is_object() {
        return Err(invalid());
    }
    for def in raw["definitions"].as_array().ok_or_else(invalid)? {
        for field in ["key", "guard", "base", "descend", "target", "combine"] {
            if !def[field].is_object() {
                return Err(invalid());
            }
        }
    }
    for arg in raw["args"].as_array().ok_or_else(invalid)? {
        if arg
            .as_array()
            .is_some_and(|a| a.iter().any(|x| !x.is_number()))
            || (arg.is_object() && !arg["dtype"].is_string())
        {
            return Err(invalid());
        }
    }
    serde_json::from_value(raw).map_err(|_| invalid())
}

pub fn run(project: Project, bytes: &[u8]) -> Result<Value, Diagnostic> {
    if project.schema_version != 2 {
        return Err(Diagnostic::new("VERSION", "/schema_version"));
    }
    let request = parse(bytes)?;
    let mut library = RecursiveLibrary::new(project.subgraphs)?;
    library.register(
        request
            .definitions
            .into_iter()
            .map(|d| RecursiveDef {
                key: d.key,
                guard: d.guard,
                base: d.base,
                descend: d.descend,
                target: d.target,
                combine: d.combine,
            })
            .collect(),
    )?;
    library.invoke(&request.entry, request.args, request.limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_named_objects_and_unambiguous_values() {
        let key = json!({"id":"計測","version":2});
        let mut request = json!({
            "entry":key,"definitions":[{
                "key":key,"guard":key,"base":key,"descend":key,"target":key,"combine":key
            }],"args":[3,[2,4],{"dtype":"i32","value":"3"}],"limit":4
        });
        let read = |v: &serde_json::Value| parse(&serde_json::to_vec(v).unwrap());
        assert!(read(&request).is_ok());
        request["args"][2] = json!(["i32", "3"]);
        assert!(read(&request).is_err());
        request["args"] = json!([]);
        request["definitions"][0]["base"] = json!(["x", 2]);
        assert!(read(&request).is_err());
        request["definitions"][0]["base"] = key;
        request["definitions"][0]["extra"] = json!(true);
        assert!(read(&request).is_err());
        assert!(parse(br#"{"entry":{"id":"x","version":2},"definitions":[],"args":[],"limit":1,"limit":2}"#).is_err());
    }
}

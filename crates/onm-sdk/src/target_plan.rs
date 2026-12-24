//! Static target compatibility and scheduling. No engine or device is started.
use onm_core::{Diagnostic, GraphRef, Op, Project, validate_project};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Compute,
    Mock,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct UnsupportedNode {
    pub scope: Option<GraphRef>,
    pub id: String,
    pub operation: &'static str,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct GraphPlan {
    pub scope: Option<GraphRef>,
    pub levels: Vec<Vec<String>>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct BuildPlan {
    pub target: Target,
    pub unsupported: Vec<UnsupportedNode>,
    /// Main graph followed by all definitions in project order, or empty on incompatibility.
    pub graphs: Vec<GraphPlan>,
}

pub fn plan_target(project: &Project, target: Target) -> Result<BuildPlan, Diagnostic> {
    let program = validate_project(project)?;
    let scopes = std::iter::once((None, &project.graph)).chain(
        project
            .subgraphs
            .iter()
            .map(|def| (Some(def.key()), &def.graph)),
    );
    let mut result = BuildPlan {
        target,
        unsupported: vec![],
        graphs: vec![],
    };
    let mut has_acquisition = false;
    for (scope, graph) in scopes.clone() {
        for node in &graph.nodes {
            if matches!(node.op, Op::Acquire { .. }) {
                has_acquisition = true;
                if target == Target::Compute {
                    result.unsupported.push(UnsupportedNode {
                        scope: scope.clone(),
                        id: node.id.clone(),
                        operation: "acquire",
                    });
                }
            }
        }
    }
    if !result.unsupported.is_empty() {
        return Ok(result);
    }
    if has_acquisition {
        // Reuse mock preflight for channel, task and conflict checks only.
        crate::acquisition::Batch::prepare(project)?;
    }
    for (scope, graph) in scopes {
        let plan = match &scope {
            None => &program.main,
            Some(key) => &program.bodies[key],
        };
        let levels = plan
            .levels
            .iter()
            .map(|level| level.iter().map(|&i| graph.nodes[i].id.clone()).collect())
            .collect();
        result.graphs.push(GraphPlan { scope, levels });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, to_value};

    fn source() -> Project {
        Project::read(
            br#"{
            "schema_version":2,"graph":{"nodes":[
                {"id":"n3","op":{"acquire":{"plan":{
                  "device":"mock0","name":"test","channels":["ai0"],"hz":200,
                  "samples":400,"capacity":400,"deadline_ms":2500
                },"channel":0}}},
                {"id":"view","op":"display","inputs":["n3"]}
            ]},"subgraphs":[],"layout":{}
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn switching_targets_rechecks_capabilities_and_mock_conflicts() {
        let mut project = source();
        let mock = plan_target(&project, Target::Mock).unwrap();
        assert_eq!(
            to_value(mock).unwrap(),
            json!({
                "target":"mock","unsupported":[],
                "graphs":[{"scope":null,"levels":[["n3"],["view"]]}]
            })
        );
        let mut other = project.graph.nodes[0].clone();
        other.id = "n4".into();
        project.graph.nodes.push(other);
        let compute = plan_target(&project, Target::Compute).unwrap();
        assert_eq!(
            to_value(compute).unwrap(),
            json!({
                "target":"compute","unsupported":[
                    {"scope":null,"id":"n3","operation":"acquire"},
                    {"scope":null,"id":"n4","operation":"acquire"}
                ],"graphs":[]
            })
        );
        assert!(plan_target(&project, Target::Mock).is_err());
    }

    #[test]
    fn replans_after_edits_and_includes_unused_definitions() {
        let mut project = Project::read(
            br#"{
            "schema_version":2,"graph":{"nodes":[
                {"id":"n1","op":{"constant":1}},
                {"id":"n2","op":"display","inputs":["n1"]}
            ]},"subgraphs":[{"id":"helper","version":2,"graph":{
                "nodes":[{"id":"x","op":{"constant":1}}]
            },"output":"x","stop":null}],"layout":{}
        }"#,
        )
        .unwrap();
        let before = plan_target(&project, Target::Compute).unwrap();
        assert_eq!(
            to_value(before.graphs).unwrap(),
            json!([
                {"scope":null,"levels":[["n1"],["n2"]]},
                {"scope":{"id":"helper","version":2},"levels":[["x"]]}
            ])
        );
        project.graph.nodes.pop();
        let after = plan_target(&project, Target::Compute).unwrap();
        assert_eq!(after.graphs[0].levels, [["n1"]]);
        project.subgraphs[0].graph.nodes.clear();
        assert!(plan_target(&project, Target::Compute).is_err());
    }
}

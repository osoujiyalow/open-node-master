use super::prepare_library;
use crate::{Diagnostic, GraphRef, Subgraph, Type};
use std::collections::BTreeSet;

/// Select a versioned definition without executing it or inserting casts.
/// Exact supplied arguments outrank all lossless scalar promotions. Omitted
/// trailing defaults do not break ties. Containers must match exactly.
pub fn select_implementation(
    definitions: &[Subgraph],
    candidates: &[GraphRef],
    inputs: &[Type],
) -> Result<GraphRef, Diagnostic> {
    for (index, input) in inputs.iter().enumerate() {
        let code = match input {
            Type::Tensor { rank: 0, .. } => "SHAPE",
            Type::Scalar(crate::Kind::F64) => "TYPE",
            Type::Number
            | Type::Scalar(_)
            | Type::Vector(_)
            | Type::Tensor { .. }
            | Type::Bool
            | Type::Text
            | Type::Array => continue,
            _ => "TYPE",
        };
        return Err(Diagnostic::new(code, &format!("/inputs/{index}")));
    }
    let planner = prepare_library(definitions)?;
    let mut exact = Vec::new();
    let mut promoted = Vec::new();
    for key in candidates.iter().collect::<BTreeSet<_>>() {
        let signature = planner
            .signatures
            .get(key)
            .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))?;
        if inputs.len() > signature.params.len()
            || signature.required.range(inputs.len()..).next().is_some()
        {
            continue;
        }
        let supplied = &signature.params[..inputs.len()];
        if inputs == supplied {
            exact.push(key);
        } else if inputs.iter().zip(supplied).all(|(input, parameter)| {
            input == parameter ||
                matches!((input.numeric(), parameter.numeric()), (Ok(src), Ok(dst)) if dst.fits(src))
        }) {
            promoted.push(key);
        }
    }
    let best = if exact.is_empty() { promoted } else { exact };
    match best.as_slice() {
        [key] => Ok((*key).clone()),
        [] => Err(Diagnostic::new("NO_IMPLEMENTATION", "")),
        _ => Err(Diagnostic::new("AMBIGUOUS_IMPLEMENTATION", "")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Kind;
    use serde_json::json;

    fn identity(version: u32, ty: Type) -> Subgraph {
        serde_json::from_value(json!({
            "id":"convert", "version":version, "output":"x",
            "graph":{"nodes":[{"id":"x","op":{"param":{"index":0,"ty":ty}}}]}
        }))
        .unwrap()
    }

    #[test]
    fn exact_or_lossless_independent_of_order_and_repetitions() {
        let i32_ty = Type::Scalar(Kind::I32);
        let defs = [identity(1, i32_ty), identity(2, Type::Number)];
        let mut keys = [defs[0].key(), defs[1].key(), defs[0].key()];
        for _ in 0..3 {
            let choose = |arg| select_implementation(&defs, &keys, &[arg]);
            assert_eq!(choose(i32_ty), Ok(defs[0].key()));
            assert_eq!(choose(Type::Scalar(Kind::U32)), Ok(defs[1].key()));
            assert_eq!(
                choose(Type::Scalar(Kind::I16)).unwrap_err().code,
                "AMBIGUOUS_IMPLEMENTATION"
            );
            for arg in [Type::Text, Type::Scalar(Kind::I64), Type::Vector(Kind::I32)] {
                assert_eq!(choose(arg).unwrap_err().code, "NO_IMPLEMENTATION");
            }
            keys.rotate_left(1);
        }
    }

    #[test]
    fn check_every_candidate_and_reject_ambiguous_exact_matches() {
        let defs = [identity(1, Type::Text), identity(2, Type::Text)];
        let keys = [defs[0].key(), defs[1].key()];
        let choose = |defs: &[Subgraph], keys: &[GraphRef]| {
            select_implementation(defs, keys, &[Type::Text])
                .unwrap_err()
                .code
        };
        assert_eq!(choose(&defs, &keys), "AMBIGUOUS_IMPLEMENTATION");
        assert_eq!(choose(&defs[..1], &keys), "UNKNOWN_GRAPH");
        assert_eq!(choose(&defs, &[]), "NO_IMPLEMENTATION");
    }

    #[test]
    fn only_trailing_defaults_may_be_omitted() {
        let mut def = identity(1, Type::Text);
        def.graph.nodes.push(
            serde_json::from_value(json!({
                "id":"scale","op":{"param":{"index":1,"ty":"number","default":1.0}}
            }))
            .unwrap(),
        );
        let keys = [def.key()];
        let defs = [def];
        let choose = |args: &[Type]| select_implementation(&defs, &keys, args);
        assert_eq!(choose(&[Type::Text]), Ok(defs[0].key()));
        assert_eq!(
            choose(&[Type::Text, Type::Scalar(Kind::I16)]),
            Ok(defs[0].key())
        );
        assert_eq!(choose(&[]).unwrap_err().code, "NO_IMPLEMENTATION");
        assert_eq!(
            choose(&[Type::Text; 3]).unwrap_err().code,
            "NO_IMPLEMENTATION"
        );
    }
}

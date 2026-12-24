//! SUB-011. Describe the fixed signature without evaluating the body.
#![forbid(unsafe_code)]

use onm_core::{GraphRef, Project, Subgraph, i18n::Lang};
use onm_sdk::subgraph_help;
use std::collections::BTreeMap;

fn definitions() -> Vec<Subgraph> {
    // Both parameter storage and auxiliary node order are deliberately
    // reversed. The primary result would fail at runtime for any invocation.
    Project::read(
        r#"{
            "schema_version":2,"graph":{"nodes":[]},"layout":{},
            "subgraphs":[
              {"id":"計測","version":1,"output":"legacy",
                "graph":{"nodes":[{"id":"legacy","op":{"constant":true}}]}},
              {"id":"計測","version":2,"output":"ratio","exports":["zScaled","aPositive"],
                "graph":{"nodes":[
                    {"id":"gain","op":{"param":{"index":1,"ty":"number","default":1.5}}},
                    {"id":"sample","op":{"param":{"index":0,"ty":"number"}}},
                    {"id":"privateZero","op":{"constant":0}},
                    {"id":"aPositive","op":"greater","inputs":["sample","privateZero"]},
                    {"id":"zScaled","op":"multiply","inputs":["sample","gain"]},
                    {"id":"ratio","op":"divide","inputs":["zScaled","privateZero"]}
                ]}}
            ]
        }"#
        .as_bytes(),
    )
    .unwrap()
    .subgraphs
}

#[test]
fn bilingual_help_uses_signature_order_defaults_and_raw_text() {
    let defs = definitions();
    let original = defs.clone();
    let markup = r#"<strong title="説明">入力値 & 係数</strong> **raw**"#;
    let descriptions = BTreeMap::from([
        ("sample".into(), markup.into()),
        ("ratio".into(), "測定値 / Reading".into()),
        ("zScaled".into(), "増幅後 / Scaled".into()),
        ("aPositive".into(), "符号 / Sign".into()),
    ]);
    for lang in [Lang::Ja, Lang::En] {
        let help = subgraph_help(&defs, &defs[1].key(), &descriptions, lang).unwrap();
        for expected in [
            "計測",
            "2",
            "f64",
            "1.5",
            "bool",
            markup,
            "測定値 / Reading",
            "増幅後 / Scaled",
            "符号 / Sign",
        ] {
            assert!(help.contains(expected), "{expected} missing in {help}");
        }
        assert!(
            !help.contains("privateZero") && !help.contains("legacy"),
            "{help}"
        );
        let ports = ["sample", "gain", "ratio", "zScaled", "aPositive"];
        let positions = ports.map(|port| {
            help.find(port)
                .unwrap_or_else(|| panic!("{port} missing in {help}"))
        });
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{help}");
        let optional = &help[positions[1]..positions[2]];
        assert!(optional.contains("1.5"), "{help}");
        let localized = match lang {
            Lang::Ja => ["入力", "必須", "任意", "出力"],
            Lang::En => ["input", "required", "optional", "output"],
        };
        for word in localized {
            assert!(
                help.to_lowercase().contains(word),
                "{word} missing in {help}"
            );
        }
        if lang == Lang::Ja {
            assert!(help.lines().next().unwrap().contains("版2"), "{help}");
            assert!(
                optional.contains("未記入") && optional.contains("既定値"),
                "{help}"
            );
        } else {
            assert!(help.lines().next().unwrap().contains("Version 2"), "{help}");
            assert!(
                optional.contains("Not provided") && optional.contains("Default"),
                "{help}"
            );
        }
    }
    assert_eq!(defs, original);
}

#[test]
fn fixed_version_never_falls_back_or_merges_other_public_ports() {
    let defs = definitions();
    let descriptions = BTreeMap::new();
    let older = subgraph_help(&defs, &defs[0].key(), &descriptions, Lang::En).unwrap();
    assert!(older.contains("legacy") && !older.contains("gain") && !older.contains("zScaled"));
    let missing = GraphRef {
        id: "計測".into(),
        version: 3,
    };
    assert_eq!(
        subgraph_help(&defs, &missing, &descriptions, Lang::Ja)
            .unwrap_err()
            .code,
        "UNKNOWN_GRAPH"
    );
}

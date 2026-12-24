//! Exercise selection before loading a project, with no device adapters.
use onm_core::{
    Project,
    build_regions::{Region, select_region},
};
use std::collections::BTreeMap;

#[test]
fn only_load_and_execute_the_active_project() {
    let mut conditions = BTreeMap::from([("模擬".into(), true), ("other".into(), true)]);
    let mut candidates = [
        Region {
            id: "A".into(),
            condition: "模擬".into(),
            value: "bilingual.onm",
        },
        Region {
            id: "B".into(),
            condition: "other".into(),
            value: "missing.onm",
        },
    ];
    let mut opened = Vec::new();
    let mut load = |path: &str| {
        opened.push(path.to_owned());
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples")
            .join(path);
        Project::read(&std::fs::read(file).unwrap()).unwrap()
    };
    for _ in 0..2 {
        let err = select_region(&conditions, &candidates)
            .map(|r| load(r.value))
            .unwrap_err();
        assert_eq!(err.matched, ["A", "B"]);
        candidates.reverse();
    }
    conditions.insert("other".into(), false);
    let project = select_region(&conditions, &candidates)
        .map(|r| load(r.value))
        .unwrap();
    assert_eq!(opened, ["bilingual.onm"]);
    assert!(
        !onm_engine::run_project(&project, 1)
            .unwrap()
            .outputs
            .is_empty()
    );
}

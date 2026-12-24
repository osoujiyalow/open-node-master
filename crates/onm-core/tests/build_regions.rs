//! CTL-012: validate all build conditions before opening any resources.
use onm_core::build_regions::{Region, SelectionError, select_region};
use std::cell::Cell;
use std::collections::BTreeMap;

fn region<T>(id: &str, condition: &str, value: T) -> Region<T> {
    Region {
        id: id.into(),
        condition: condition.into(),
        value,
    }
}

fn rejected<T>(conditions: &BTreeMap<String, bool>, regions: &[Region<T>]) -> SelectionError {
    match select_region(conditions, regions) {
        Ok(r) => panic!("unexpected selection: {}", r.id),
        Err(err) => err,
    }
}

// The payload is deliberately not Clone. Only the caller may open it after
// selection, and opening the returned reference must affect the original mock.
#[derive(Default)]
struct MockResource {
    opens: Cell<usize>,
}

impl MockResource {
    fn open(&self) {
        self.opens.set(self.opens.get() + 1);
    }
}

#[test]
fn ambiguous_regions_report_both_ids_in_either_order_without_opening_resources() {
    let conditions = BTreeMap::from([("a".into(), true), ("b".into(), true)]);
    let mut regions = [
        region("A", "a", MockResource::default()),
        region("B", "b", MockResource::default()),
    ];
    for _ in 0..2 {
        let result = select_region(&conditions, &regions).map(|r| r.value.open());
        let Err(err) = result else {
            panic!("opening with multiple matches must fail");
        };
        assert_eq!(err.matched, ["A", "B"]);
        assert!(err.unknown.is_empty() && err.invalid.is_empty());
        assert!(regions.iter().all(|r| r.value.opens.get() == 0));
        regions.reverse();
    }
}

#[test]
fn only_the_unique_match_is_opened_and_its_payload_is_borrowed() {
    let mut regions = [
        region("B", "b", MockResource::default()),
        region("A", "a", MockResource::default()),
    ];
    for _ in 0..2 {
        let chosen = {
            // Neither the conditions nor their unused true flag affects the
            // lifetime of the selected reference or the number of matches.
            let conditions = BTreeMap::from([
                ("a".into(), true),
                ("b".into(), false),
                ("unrelated".into(), true),
            ]);
            select_region(&conditions, &regions).expect("A is the sole match")
        };
        assert_eq!(chosen.id, "A");
        assert!(regions.iter().any(|r| std::ptr::eq(r, chosen)));
        chosen.value.open();
        assert_eq!(chosen.value.opens.get(), 1);
        for r in &regions {
            assert_eq!(r.value.opens.replace(0), usize::from(r.id == "A"));
        }
        regions.reverse();
    }
}

#[test]
fn empty_candidates_and_all_false_have_no_matches() {
    let conditions = BTreeMap::from([("off".into(), false)]);
    let regions = [region("A", "off", ()), region("B", "off", ())];
    for candidates in [&regions[..0], &regions[..1], &regions[..]] {
        let err = rejected(&conditions, candidates);
        assert!(err.matched.is_empty());
        assert!(err.unknown.is_empty());
        assert!(err.invalid.is_empty());
    }
}

#[test]
fn a_single_match_cannot_mask_unknown_conditions() {
    let conditions = BTreeMap::from([("on".into(), true)]);
    let mut regions = [
        region("A", "on", ()),
        region("B", "zeta", ()),
        region("C", "alpha", ()),
        region("D", "zeta", ()),
    ];
    for _ in 0..2 {
        let err = rejected(&conditions, &regions);
        assert_eq!(err.matched, ["A"]);
        assert_eq!(err.unknown, ["alpha", "zeta"]);
        assert!(err.invalid.is_empty());
        regions.reverse();
    }
    let err = rejected(&BTreeMap::new(), &regions);
    assert_eq!(err.unknown, ["alpha", "on", "zeta"]);
    assert!(err.matched.is_empty());
}

#[test]
fn all_matches_are_collected_even_when_predicates_repeat_or_are_unknown() {
    let conditions = BTreeMap::from([("on".into(), true), ("off".into(), false)]);
    let regions = [
        region("Z", "on", ()),
        region("D", "off", ()),
        region("A", "on", ()),
        region("B", "missing", ()),
        region("C", "on", ()),
    ];
    let err = rejected(&conditions, &regions);
    assert_eq!(err.matched, ["A", "C", "Z"]);
    assert_eq!(err.unknown, ["missing"]);
    assert!(err.invalid.is_empty());
}

#[test]
fn invalid_ids_and_empty_conditions_also_reject_otherwise_unique_matches() {
    let conditions = BTreeMap::from([("on".into(), true), ("off".into(), false)]);
    let mut regions = [
        region("A", "on", ()),
        region("Z", "off", ()),
        region("Z", "off", ()),
        region("", "off", ()),
        region("B", "", ()),
        region("C", "off", ()),
        region("Z", "off", ()),
        region("C", "off", ()),
    ];
    for _ in 0..2 {
        let err = rejected(&conditions, &regions);
        assert_eq!(err.invalid, ["", "B", "C", "Z"]);
        assert_eq!(err.matched, ["A"]);
        assert!(err.unknown.is_empty());
        regions.reverse();
    }
    let duplicate = [region("A", "on", ()), region("A", "off", ())];
    assert_eq!(rejected(&conditions, &duplicate).invalid, ["A"]);
    let duplicate = [region("A", "on", ()), region("A", "on", ())];
    let err = rejected(&conditions, &duplicate);
    assert_eq!(err.invalid, ["A"]);
    assert_eq!(err.matched, ["A"]);
}

#[test]
fn japanese_ids_and_conditions_are_compared_without_normalization() {
    let composed = "が";
    let decomposed = "か\u{3099}";
    let regions = [
        region(composed, composed, "計測開始"),
        region(decomposed, decomposed, "停止"),
    ];
    let mut conditions = BTreeMap::from([(composed.into(), true)]);
    let err = rejected(&conditions, &regions);
    assert_eq!(err.unknown, [decomposed]);
    assert_eq!(err.matched, [composed]);
    assert!(err.invalid.is_empty());
    conditions.insert(decomposed.into(), false);
    let selected = select_region(&conditions, &regions).expect("unique match");
    assert_eq!(selected.value, "計測開始");
    assert_eq!(selected.id.as_bytes(), composed.as_bytes());
    conditions.insert(decomposed.into(), true);
    let err = rejected(&conditions, &regions);
    assert_eq!(err.matched, [decomposed, composed]);
}

#[test]
fn blank_names_are_invalid_but_surrounding_spaces_are_significant() {
    let conditions = BTreeMap::from([
        ("本番".into(), false),
        (" 本番 ".into(), true),
        ("　".into(), true),
    ]);
    let regions = [region(" A ", " 本番 ", ()), region("A", "本番", ())];
    let selected = select_region(&conditions, &regions).expect("exact spelling");
    assert_eq!(selected.id, " A ");
    let invalid = [region("　", "本番", ()), region("B", "　", ())];
    let err = rejected(&conditions, &invalid);
    assert_eq!(err.invalid, ["B", "　"]);
    assert!(err.unknown.is_empty());
}

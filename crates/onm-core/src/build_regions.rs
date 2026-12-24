//! Select one build region before acquiring any resources (CTL-012).
use std::collections::{BTreeMap, BTreeSet};

/// A named candidate. Store a descriptor or a lazy initializer in `value`
/// when constructing the payload itself would open a device or file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region<T> {
    pub id: String,
    pub condition: String,
    pub value: T,
}

/// All three lists are sorted and deduplicated, independent of input order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectionError {
    /// Region IDs whose conditions were true, including any invalid IDs.
    pub matched: Vec<String>,
    /// Nonblank condition names missing from the build configuration.
    pub unknown: Vec<String>,
    /// Blank or duplicate region IDs, and IDs of regions with blank conditions.
    pub invalid: Vec<String>,
}

/// Evaluate every candidate and borrow the sole match without inspecting its
/// payload. Names are tested for blankness only. All lookups and ID comparisons
/// use the original UTF-8 text, including any surrounding whitespace.
///
/// # Errors
/// Returns a complete report for invalid IDs, blank or unknown conditions,
/// or a match count other than one. No matches may yield three empty lists.
pub fn select_region<'a, T>(
    conditions: &BTreeMap<String, bool>,
    regions: &'a [Region<T>],
) -> Result<&'a Region<T>, SelectionError> {
    let mut seen = BTreeSet::new();
    let mut matched = Vec::new();
    let mut unknown = BTreeSet::new();
    let mut invalid = BTreeSet::new();

    for region in regions {
        let id = region.id.as_str();
        let condition = region.condition.as_str();
        if id.trim().is_empty() || !seen.insert(id) {
            invalid.insert(id);
        }
        if condition.trim().is_empty() {
            invalid.insert(id);
            continue;
        }
        match conditions.get(condition) {
            Some(true) => matched.push(region),
            Some(false) => {}
            None => {
                unknown.insert(condition);
            }
        }
    }

    if invalid.is_empty() && unknown.is_empty() && matched.len() == 1 {
        return Ok(matched[0]);
    }
    let matched: BTreeSet<_> = matched.iter().map(|r| r.id.as_str()).collect();
    let names = |set: BTreeSet<&str>| set.into_iter().map(String::from).collect();
    Err(SelectionError {
        matched: names(matched),
        unknown: names(unknown),
        invalid: names(invalid),
    })
}

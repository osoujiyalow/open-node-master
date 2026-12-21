//! Stable enum identity is the pair (type_id, id). Labels and list order
//! are presentation data. Deserialized drafts are checked before use.
use crate::{Diagnostic, i18n::Lang};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumDefinition {
    pub type_id: String,
    pub items: Vec<EnumItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumItem {
    pub id: u32,
    /// Original name, kept even if localized labels are present.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ja: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumValue {
    pub type_id: String,
    pub id: u32,
}

impl EnumItem {
    /// Do not trim or normalize actual label contents.
    pub fn label(&self, lang: Lang) -> &str {
        match lang {
            Lang::Ja => self.ja.as_deref(),
            Lang::En => self.en.as_deref(),
        }
        .filter(|label| !label.trim().is_empty())
        .unwrap_or(&self.name)
    }
}

impl EnumDefinition {
    fn error(&self, code: &'static str, id: u32) -> Diagnostic {
        Diagnostic::new(code, &format!("{}#{id}", self.type_id))
    }

    // Rebuild from the current draft, so edits and deletions never use a stale index.
    fn index(&self) -> Result<BTreeMap<u32, &EnumItem>, Diagnostic> {
        if self.type_id.trim().is_empty() {
            return Err(Diagnostic::new("ENUM_EMPTY", &self.type_id));
        }
        let mut index = BTreeMap::new();
        for item in &self.items {
            if item.name.trim().is_empty() {
                return Err(self.error("ENUM_EMPTY", item.id));
            }
            if index.insert(item.id, item).is_some() {
                return Err(self.error("ENUM_DUPLICATE", item.id));
            }
        }
        Ok(index)
    }

    pub fn validate(&self) -> Result<(), Diagnostic> {
        self.index().map(|_| ())
    }

    pub fn lookup(&self, id: u32) -> Result<&EnumItem, Diagnostic> {
        self.index()?
            .get(&id)
            .copied()
            .ok_or_else(|| self.error("ENUM_UNKNOWN", id))
    }

    pub fn select(&self, id: u32) -> Result<EnumValue, Diagnostic> {
        self.lookup(id)?;
        Ok(EnumValue {
            type_id: self.type_id.clone(),
            id,
        })
    }

    /// A deleted selection stays unresolved. Never substitute the first item.
    pub fn resolve(&self, value: &EnumValue) -> Result<&EnumItem, Diagnostic> {
        if value.type_id != self.type_id {
            return Err(self.error("ENUM_TYPE", value.id));
        }
        self.lookup(value.id)
    }

    fn case_index<T>(
        &self,
        arms: &BTreeMap<u32, T>,
    ) -> Result<BTreeMap<u32, &EnumItem>, Diagnostic> {
        let index = self.index()?;
        if let Some(&unknown) = arms.keys().find(|&id| !index.contains_key(id)) {
            return Err(self.error("ENUM_UNKNOWN", unknown));
        }
        Ok(index)
    }

    /// IDs lacking an explicit case, in stable numeric order. A branch
    /// belonging to a deleted item must be repaired, not silently ignored.
    pub fn coverage<T>(&self, arms: &BTreeMap<u32, T>) -> Result<Vec<u32>, Diagnostic> {
        Ok(self
            .case_index(arms)?
            .into_keys()
            .filter(|id| !arms.contains_key(id))
            .collect())
    }

    /// Check exhaustiveness even when the selected case itself exists.
    /// A default handles only declared values without an explicit branch.
    pub fn dispatch<'a, T>(
        &self,
        value: &EnumValue,
        arms: &'a BTreeMap<u32, T>,
        default: Option<&'a T>,
    ) -> Result<&'a T, Diagnostic> {
        if value.type_id != self.type_id {
            return Err(self.error("ENUM_TYPE", value.id));
        }
        let index = self.case_index(arms)?;
        if !index.contains_key(&value.id) {
            return Err(self.error("ENUM_UNKNOWN", value.id));
        }
        if default.is_none() {
            if let Some(id) = index.into_keys().find(|id| !arms.contains_key(id)) {
                return Err(self.error("ENUM_MISSING", id));
            }
        }
        arms.get(&value.id)
            .or(default)
            .ok_or_else(|| self.error("ENUM_MISSING", value.id))
    }
}

pub(crate) fn read_arms<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<u32, crate::Value>, D::Error> {
    use serde::de::Error;
    crate::project::unique_map(d)?
        .into_iter()
        .map(|(key, value)| {
            let id = key.parse::<u32>().map_err(D::Error::custom)?;
            if id.to_string() != key {
                return Err(D::Error::custom("noncanonical enum ID"));
            }
            Ok((id, value))
        })
        .collect()
}

pub(crate) fn read_default<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<crate::Value>, D::Error> {
    crate::Value::deserialize(d).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definition() -> EnumDefinition {
        serde_json::from_str(
            r#"{
            "type_id":"動作",
            "items":[
                {"id":0,"name":"停止"},
                {"id":2,"name":"運転","ja":"計測中","en":"Run"}
            ]
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn sparse_ids_are_independent_of_positions_and_labels() {
        let mut def = definition();
        let value = def.select(2).unwrap();
        assert_eq!(def.lookup(2).unwrap().name, "運転");
        assert_eq!(def.select(1).unwrap_err().code, "ENUM_UNKNOWN");
        def.items.reverse();
        assert_eq!(def.resolve(&value).unwrap().name, "運転");
        assert_eq!(def.select(1).unwrap_err().code, "ENUM_UNKNOWN");
        def.items[1].name = "運転".into();
        assert_eq!(def.select(0).unwrap().id, 0);
        def.items[1].id = 2;
        assert_eq!(def.select(2).unwrap_err().code, "ENUM_DUPLICATE");
    }

    #[test]
    fn rename_and_reload_preserve_the_selected_case_and_wiring() {
        let mut def = definition();
        let value = def.select(2).unwrap();
        let arms = BTreeMap::from([(0, "off"), (2, "capture")]);
        let original = serde_json::to_vec(&def).unwrap();
        assert_eq!(def.resolve(&value).unwrap().label(Lang::Ja), "計測中");
        assert_eq!(def.dispatch(&value, &arms, None), Ok(&"capture"));
        assert_eq!(serde_json::to_vec(&def).unwrap(), original);
        def.items[1].ja = Some("収録中".into());
        def.items.reverse();
        let bytes = serde_json::to_vec(&(def, &value)).unwrap();
        let (def, reloaded): (EnumDefinition, EnumValue) = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reloaded, value);
        let item = def.resolve(&reloaded).unwrap();
        assert_eq!(item.label(Lang::Ja), "収録中");
        assert_eq!(item.label(Lang::En), "Run");
        assert_eq!(def.dispatch(&reloaded, &arms, None), Ok(&"capture"));
    }

    #[test]
    fn selection_never_falls_back_after_deletion_or_type_change() {
        let mut def = definition();
        def.items[1].id = 7;
        let selected = def.select(7).unwrap();
        def.items.reverse();
        assert_eq!(def.resolve(&selected).unwrap().label(Lang::En), "Run");
        let arms = BTreeMap::from([(0, false)]);
        def.type_id = "別の型".into();
        assert_eq!(
            def.dispatch(&selected, &arms, Some(&true))
                .unwrap_err()
                .code,
            "ENUM_TYPE"
        );
        def.type_id = selected.type_id.clone();
        def.items.remove(0);
        assert_eq!(
            def.dispatch(&selected, &arms, Some(&true))
                .unwrap_err()
                .code,
            "ENUM_UNKNOWN"
        );
        assert_eq!(selected.id, 7);
    }

    #[test]
    fn adding_an_item_requires_coverage_even_for_another_selection() {
        let mut def = definition();
        let selected = def.select(0).unwrap();
        let mut arms = BTreeMap::from([(0, "off"), (2, "on")]);
        assert!(def.coverage(&arms).unwrap().is_empty());
        let mut added = def.items[0].clone();
        added.id = u32::MAX;
        def.items.push(added);
        assert_eq!(def.coverage(&arms).unwrap(), [u32::MAX]);
        assert_eq!(
            def.dispatch(&selected, &arms, None).unwrap_err().code,
            "ENUM_MISSING"
        );
        assert_eq!(def.dispatch(&selected, &arms, Some(&"other")), Ok(&"off"));
        let new_value = def.select(u32::MAX).unwrap();
        assert_eq!(
            def.dispatch(&new_value, &arms, Some(&"other")),
            Ok(&"other")
        );
        arms.insert(1, "unknown");
        assert_eq!(def.coverage(&arms).unwrap_err().code, "ENUM_UNKNOWN");
    }

    #[test]
    fn preserve_utf8_and_reject_invalid_identifiers() {
        let mut def = definition();
        def.items[0].name = "か\u{3099}".into();
        def.items[0].en = Some(" ".into());
        assert_eq!(def.lookup(0).unwrap().label(Lang::En), "か\u{3099}");
        assert_ne!(def.lookup(0).unwrap().label(Lang::Ja), "が");
        assert!(serde_json::from_str::<EnumValue>(r#"{"type_id":"x","id":4294967296}"#).is_err());
        def.items[0].name.clear();
        assert_eq!(def.validate().unwrap_err().code, "ENUM_EMPTY");
        def.items.clear();
        def.type_id.clear();
        assert_eq!(def.validate().unwrap_err().code, "ENUM_EMPTY");
    }
}

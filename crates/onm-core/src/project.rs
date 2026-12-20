//! Phase 2.5 executable subset. Unknown semantic fields are errors.
use crate::{Diagnostic, Graph};
use serde::{
    Deserialize, Deserializer, Serialize,
    de::{self, MapAccess, Visitor},
};
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub schema_version: u32,
    pub graph: Graph,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subgraphs: Vec<crate::Subgraph>,
    #[serde(default, deserialize_with = "unique_map")]
    pub layout: BTreeMap<String, serde_json::Value>,
}

impl Project {
    pub fn read(bytes: &[u8]) -> Result<Self, Diagnostic> {
        let text = std::str::from_utf8(bytes).map_err(|_| Diagnostic::new("UTF8", ""))?;
        let p: Self = serde_json::from_str(text).map_err(|_| Diagnostic::new("JSON", ""))?;
        if p.schema_version != 1 {
            return Err(Diagnostic::new("VERSION", ""));
        }
        Ok(p)
    }
}

// A duplicate key must not silently redirect execution to the last case.
pub(crate) fn unique_map<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<BTreeMap<String, T>, D::Error> {
    struct Unique<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Unique<T> {
        type Value = BTreeMap<String, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("unique keys")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut values = BTreeMap::new();
            while let Some((key, value)) = map.next_entry()? {
                if values.insert(key, value).is_some() {
                    return Err(de::Error::custom("duplicate key"));
                }
            }
            Ok(values)
        }
    }
    d.deserialize_map(Unique(std::marker::PhantomData))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_case_after_unescaping_is_invalid() {
        let json = r#"{"schema_version":1,"graph":{"nodes":[{"id":"A","op":{"case":{"arms":{"あ":1,"\u3042":2},"default":0}}}]}}"#;
        assert_eq!(Project::read(json.as_bytes()).unwrap_err().code, "JSON");
    }
    #[test]
    fn roundtrip_keeps_ids_and_unmodified_unicode() {
        let json = r#"{"schema_version":1,"layout":{"A":{"x":1}},"graph":{"nodes":[{"id":"A","label":"計測 Test","op":{"constant":"か\u3099"}}]}}"#;
        let p = Project::read(json.as_bytes()).unwrap();
        let bytes = serde_json::to_vec(&p).unwrap();
        assert!(std::str::from_utf8(&bytes).unwrap().contains("か\u{3099}"));
        assert_eq!(Project::read(&bytes).unwrap(), p);
    }
}

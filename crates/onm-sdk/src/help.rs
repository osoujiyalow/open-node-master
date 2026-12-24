//! SUB-011. Generate plain text from a validated library without executing it.
//! Display the result as text, never as HTML or Markdown.
use onm_core::{Diagnostic, GraphRef, Op, Subgraph, Type, Value, i18n::Lang, public_types};
use std::collections::BTreeMap;
use std::io::{self, Write};

const MAX_HELP_BYTES: usize = 8 * 1024 * 1024;

#[derive(Default)]
struct Text(Vec<u8>);

impl Write for Text {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_HELP_BYTES - self.0.len() {
            return Err(io::Error::other("LIMIT"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn type_name(ty: Type) -> String {
    match ty {
        Type::Number => "f64".into(),
        Type::Scalar(k) => format!("{k:?}"),
        Type::Vector(k) => format!("vector<{k:?}>"),
        Type::Tensor { dtype, rank } => format!("tensor<{dtype:?}, {rank}>"),
        Type::BoolTensor { rank } => format!("tensor<bool, {rank}>"),
        Type::Array => "array<f64>".into(),
        Type::Complex(k) => format!("complex<{k:?}>"),
        Type::Set(k) => format!("set<{k:?}>"),
        Type::BoolSet => "set<bool>".into(),
        Type::BitSet { width } => format!("bits<{width}>"),
        Type::Fixed {
            dtype,
            fraction_bits,
        } => format!("fixed<{dtype:?}, {fraction_bits}>"),
        Type::RngState => "rng_state".into(),
        Type::IndexOption => "index_option".into(),
        _ => format!("{ty:?}"),
    }
    .to_ascii_lowercase()
}

/// Inputs follow parameter indices, followed by the primary output and declared
/// exports. A parameter exposed as an output retains its description twice.
pub fn subgraph_help(
    defs: &[Subgraph],
    key: &GraphRef,
    descriptions: &BTreeMap<String, String>,
    lang: Lang,
) -> Result<String, Diagnostic> {
    let types = public_types(defs, key)?;
    let def = defs
        .iter()
        .find(|d| d.id == key.id && d.version == key.version)
        .ok_or_else(|| Diagnostic::new("UNKNOWN_GRAPH", &key.id))?;
    let mut inputs: Vec<_> = def
        .graph
        .nodes
        .iter()
        .filter_map(|n| match &n.op {
            Op::Param { index, ty, default } => Some((*index, &n.id, *ty, default.as_ref())),
            _ => None,
        })
        .collect();
    inputs.sort_unstable_by_key(|p| p.0);
    let tr = |ja: &'static str, en: &'static str| if lang == Lang::Ja { ja } else { en };
    let description = |id: &str| {
        descriptions
            .get(id)
            .map(String::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(tr("未記入", "Not provided"))
    };
    let mut text = Text::default();
    let render = || -> io::Result<()> {
        writeln!(text, "{} · {}{}", key.id, tr("版", "Version "), key.version)?;
        for (index, id, ty, default) in inputs {
            write!(
                text,
                "{} {} · {} · {} · ",
                tr("入力", "Input"),
                index + 1,
                id,
                type_name(ty)
            )?;
            if let Some(value) = default {
                write!(
                    text,
                    "{} · {} ",
                    tr("任意", "Optional"),
                    tr("既定値", "Default")
                )?;
                // Stream large defaults through the same output limit.
                match value {
                    Value::Typed(s) => text.write_all(s.value.as_bytes())?,
                    _ => serde_json::to_writer(&mut text, value).map_err(io::Error::other)?,
                }
            } else {
                write!(text, "{}", tr("必須", "Required"))?;
            }
            writeln!(text, " · {}", description(id))?;
        }
        for (index, id) in std::iter::once(&def.output).chain(&def.exports).enumerate() {
            writeln!(
                text,
                "{} {} · {} · {} · {}",
                tr("出力", "Output"),
                index + 1,
                id,
                type_name(types[id]),
                description(id)
            )?;
        }
        Ok(())
    };
    render().map_err(|_| Diagnostic::new("LIMIT", &key.id))?;
    String::from_utf8(text.0).map_err(|_| Diagnostic::new("UTF8", &key.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declaration_order_default_and_dual_direction_description() {
        let def: Subgraph = serde_json::from_str(
            r#"{
            "id":"meter","version":2,"graph":{"nodes":[
                {"id":"gain","op":{"param":{"index":1,"ty":"number","default":1.5}}},
                {"id":"x","op":{"param":{"index":0,"ty":"number"}}},
                {"id":"zero","op":{"constant":0}},
                {"id":"result","op":"divide","inputs":["x","zero"]}
            ]},"output":"result","exports":["x","gain"]
        }"#,
        )
        .unwrap();
        let defs = [def];
        let key = defs[0].key();
        let mut descriptions = BTreeMap::from([("x".into(), "<em>電圧</em>".into())]);
        let help = |lang| subgraph_help(&defs, &key, &descriptions, lang).unwrap();
        let ja = help(Lang::Ja);
        assert!(ja.contains("版2"));
        assert!(ja.contains("入力 2 · gain · f64 · 任意 · 既定値 1.5 · 未記入"));
        assert_eq!(ja.matches("<em>電圧</em>").count(), 2);
        let en = help(Lang::En);
        assert!(en.contains("Input 1 · x · f64 · Required"));
        assert!(en.contains("Output 1 · result"));
        assert!(en.contains("Output 2 · x"));
        assert!(en.contains("Output 3 · gain · f64 · Not provided"));
        descriptions.insert("x".into(), "a".repeat(MAX_HELP_BYTES / 2));
        assert_eq!(
            subgraph_help(&defs, &key, &descriptions, Lang::En)
                .unwrap_err()
                .code,
            "LIMIT"
        );
    }
}

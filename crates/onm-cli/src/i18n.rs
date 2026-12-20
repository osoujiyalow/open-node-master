//! Localize presentation only. Feature IDs and JSON operation names stay stable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Ja,
    En,
}

// A requirement can cover several operations (e.g. STR-002). Use the JSON
// name, not the feature ID, to distinguish the executable operations.
const CATALOG: &[(&str, &str, &str, &str, &str)] = &[
    (
        "NUM-001",
        "constant",
        "定数（数値定数・真偽値・文字列）",
        "Constant",
        "∅ → T",
    ),
    ("NUM-002", "add", "加算", "Add", "f64, f64 → f64"),
    ("NUM-004", "multiply", "乗算", "Multiply", "f64, f64 → f64"),
    ("NUM-005", "divide", "除算", "Divide", "f64, f64 → f64"),
    (
        "LOG-003",
        "greater",
        "より大きい",
        "Greater than",
        "f64, f64 → bool",
    ),
    (
        "STR-001",
        "concat",
        "文字列連結",
        "Concatenate strings",
        "String, String → String",
    ),
    (
        "STR-002",
        "length",
        "長さ取得（文字数・Unicodeスカラー）",
        "Length (Unicode scalars)",
        "String → f64",
    ),
    (
        "STR-002",
        "byte_length",
        "長さ取得（UTF-8バイト数）",
        "Byte length (UTF-8)",
        "String → f64",
    ),
    ("CTL-003", "case", "条件分岐", "Case", "String → T"),
    (
        "DBG-009",
        "display",
        "値の監視（表示）",
        "Display value",
        "T → T",
    ),
];

impl Lang {
    fn localized(self, ja: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Ja => ja,
            Self::En => en,
        }
    }

    pub fn message(self, code: &str) -> &'static str {
        let (ja, en) = match code {
            "EMPTY_ID" => ("ノードIDが空です。", "The node ID is empty."),
            "DUPLICATE_ID" => ("ノードIDが重複しています。", "Duplicate node ID."),
            "UNKNOWN_NODE" => ("参照先のノードがありません。", "Referenced node not found."),
            "CYCLE" => ("依存関係が循環しています。", "Dependency cycle detected."),
            "ARITY" => ("入力の数が合いません。", "Incorrect number of inputs."),
            "TYPE" => ("データ型が一致しません。", "Data type mismatch."),
            "NON_FINITE" => ("数値が有限ではありません。", "Non-finite number."),
            "DIV_ZERO" => ("ゼロで除算できません。", "Division by zero."),
            "LIMIT" => ("処理上限を超えました。", "Processing limit exceeded."),
            "WORKER" => (
                "実行スレッドでエラーが発生しました。",
                "Worker thread failed.",
            ),
            "IO" => ("入出力に失敗しました。", "I/O error."),
            "UTF8" => ("入力が正しいUTF-8ではありません。", "Invalid UTF-8 input."),
            "JSON" => (
                "JSONの内容を読み取れません。",
                "Cannot decode JSON document.",
            ),
            "VERSION" => (
                "未対応の形式バージョンです。",
                "Unsupported format version.",
            ),
            "JOBS" => ("並列実行数の指定が無効です。", "Invalid worker count."),
            "ARGUMENT" => ("引数が無効です。", "Invalid argument."),
            "VALID" => ("検証に成功しました。", "Validation passed."),
            "ELAPSED" => ("経過時間", "Elapsed time"),
            _ => ("不明なエラーです。", "Unknown error."),
        };
        self.localized(ja, en)
    }

    pub fn search(self, query: &str) -> Vec<String> {
        let query = query.trim().to_ascii_lowercase();
        CATALOG
            .iter()
            .filter(|&&(id, op, ja, en, _)| {
                [id, op, ja, en]
                    .iter()
                    .any(|s| s.to_ascii_lowercase().contains(&query))
            })
            .map(|&(id, op, ja, en, signature)| {
                let first = self.localized(ja, en);
                let second = self.localized(en, ja);
                format!("{id}\t{op}\t{first} / {second}\t{signature}")
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_have_both_translations() {
        for code in [
            "EMPTY_ID",
            "DUPLICATE_ID",
            "UNKNOWN_NODE",
            "CYCLE",
            "ARITY",
            "TYPE",
            "NON_FINITE",
            "DIV_ZERO",
            "LIMIT",
            "WORKER",
            "IO",
            "UTF8",
            "JSON",
            "VERSION",
            "JOBS",
            "ARGUMENT",
            "VALID",
            "ELAPSED",
        ] {
            for lang in [Lang::Ja, Lang::En] {
                assert_ne!(lang.message(code), lang.message(""), "{code}");
            }
            assert_ne!(Lang::Ja.message(code), Lang::En.message(code));
        }
    }

    #[test]
    fn search_uses_both_languages_and_stable_keys() {
        for lang in [Lang::Ja, Lang::En] {
            assert_eq!(lang.search("").len(), 10);
            assert!(lang.search("missing-operation").is_empty());
            for &(id, op, ja, en, signature) in CATALOG {
                for query in [id, op, ja, en] {
                    assert!(
                        lang.search(query).iter().any(|line| {
                            line.starts_with(&format!("{id}\t{op}\t"))
                                && line.contains(ja)
                                && line.contains(en)
                                && line.ends_with(signature)
                        }),
                        "{lang:?} {query} {op}"
                    );
                }
            }
        }
        assert_eq!(Lang::En.search(" 加算 "), Lang::En.search("ADD"));
        assert_eq!(Lang::Ja.search("str-002").len(), 2);
        assert_eq!(Lang::Ja.search("バイト数"), Lang::Ja.search("BYTE_LENGTH"));
        assert!(Lang::Ja.search("add")[0].contains("加算 / Add"));
        assert!(Lang::En.search("add")[0].contains("Add / 加算"));
    }
}

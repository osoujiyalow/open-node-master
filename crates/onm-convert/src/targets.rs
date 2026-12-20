//! Stable target IDs are shared by the file CLI and the WASI adapter. A
//! reserved extension never enables parsing with an unrelated language.
use crate::{Diagnostic, Language};
use serde_json::{Value, json};

struct Target {
    id: &'static str,
    extensions: &'static [&'static str],
    language: Option<Language>,
}

const TARGETS: &[Target] = &[
    Target {
        id: "python",
        extensions: &[".py"],
        language: Some(Language::Python),
    },
    Target {
        id: "rust",
        extensions: &[".rs"],
        language: Some(Language::Rust),
    },
    Target {
        id: "c",
        extensions: &[".c"],
        language: None,
    },
    Target {
        id: "cpp",
        extensions: &[".cpp", ".cc", ".cxx"],
        language: None,
    },
    Target {
        id: "csharp",
        extensions: &[".cs"],
        language: None,
    },
];

pub fn languages() -> Value {
    Value::Array(
        TARGETS
            .iter()
            .map(|t| {
                json!({"id":t.id,"extensions":t.extensions,
 "import":t.language.is_some(),"export":t.language.is_some()})
            })
            .collect(),
    )
}
pub fn resolve(id: &str) -> Result<Language, Diagnostic> {
    TARGETS
        .iter()
        .find(|t| t.id == id)
        .ok_or_else(|| Diagnostic::new("ARGUMENT", ""))?
        .language
        .ok_or_else(|| Diagnostic::new("UNSUPPORTED", id))
}

#[test]
fn reserved_targets_never_fall_back() {
    assert_eq!(resolve("python"), Ok(Language::Python));
    assert_eq!(resolve("rust"), Ok(Language::Rust));
    for id in ["c", "cpp", "csharp"] {
        assert_eq!(resolve(id).unwrap_err().code, "UNSUPPORTED")
    }
    assert_eq!(resolve("py").unwrap_err().code, "ARGUMENT");
}

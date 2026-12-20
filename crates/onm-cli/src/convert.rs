//! Same conversion path for CLI files and the editor's isolated WASI worker.
use crate::{Diagnostic, LIMIT, Lang, Project, encode};
use onm_convert::{Language, emit, import};
use serde_json::json;

fn convert(
    action: &str,
    target: &str,
    bytes: &[u8],
    lang: Lang,
) -> Result<(String, String), Diagnostic> {
    let language = onm_convert::resolve(target)?;
    let output = match action {
        "import" => {
            let source = std::str::from_utf8(bytes)
                .map_err(|e| Diagnostic::new("UTF8", &format!("byte {}", e.valid_up_to())))?;
            String::from_utf8(encode(&import(source, language)?)?)
                .map_err(|_| Diagnostic::new("UTF8", ""))?
        }
        "export" => emit(&Project::read(bytes)?, language)?,
        _ => return Err(Diagnostic::new("ARGUMENT", "")),
    };
    if output.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", ""));
    }
    let profile = match language {
        Language::Python => "Python 3.11+",
        Language::Rust => "Rust 1.85+",
    };
    let info = match (lang, action) {
        (Lang::Ja, "import") => {
            "ONM v2 · 外部依存なし。変換後に入力例を確認してください。数値配線は f64 です。"
        }
        (Lang::En, "import") => {
            "ONM v2 · No external dependencies. Review the sample inputs. Numeric wires use f64."
        }
        (Lang::Ja, _) => {
            "標準機能のみ · 配置と関数呼出用の入力例は含みません。有限値と宣言型の範囲で使用してください。"
        }
        (Lang::En, _) => {
            "Standard library only · Excludes function test inputs and layout. Use finite values within declared types."
        }
    };
    Ok((output, format!("{profile} · {info}")))
}

pub fn worker(action: &str, target: &str, lang: Lang) -> Result<(), Diagnostic> {
    let bytes = crate::read_limited(std::io::stdin(), "")?;
    let (text, manifest) = convert(action, target, &bytes, lang)?;
    let mut data = json!({"manifest":manifest});
    if action == "import" {
        data["project"] =
            onm_core::parse_unique_json(text.as_bytes()).map_err(|_| Diagnostic::new("JSON", ""))?
    } else {
        data["source"] = json!(text)
    }
    println!("{data}");
    Ok(())
}

#[cfg(not(target_os = "wasi"))]
pub fn files(
    action: &str,
    target: &str,
    input: &str,
    dest: &str,
    lang: Lang,
) -> Result<(), Diagnostic> {
    let file = std::fs::File::open(input).map_err(|_| Diagnostic::new("IO", input))?;
    let bytes = crate::read_limited(file, input)?;
    let (text, manifest) = convert(action, target, &bytes, lang)?;
    crate::write_new(dest, text.as_bytes())?;
    println!("{manifest}");
    Ok(())
}

//! Measurement tables are independent of the time-series bridge format.
use super::{LIMIT, read_limited};
use onm_core::Diagnostic;
use onm_engine::{
    statistics::{column_mean, column_means, display},
    table::{Table, parse},
};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    tables: Vec<String>,
    column: usize,
    digits: u8,
}

fn calculate(request: Request) -> Result<String, Diagnostic> {
    let Request {
        tables,
        column,
        digits,
    } = request;
    if tables.len() > 256 {
        return Err(Diagnostic::new("LIMIT", "tables"));
    }
    if digits > 15 {
        return Err(Diagnostic::new("DISPLAY_DIGITS", "digits"));
    }
    let mut cells = 0;
    let mut parsed = Vec::new();
    for (index, text) in tables.into_iter().enumerate() {
        let table: Table = parse(&text, ',').map_err(|mut e| {
            e.node = format!("table={} {}", index + 1, e.node);
            e
        })?;
        cells += table.iter().map(Vec::len).sum::<usize>();
        if cells > 200_000 {
            return Err(Diagnostic::new("LIMIT", "cells"));
        }
        parsed.push(table);
    }
    let values = match parsed.as_slice() {
        [single] => vec![column_mean(single, column)?],
        many => column_means(many, column)?,
    };
    let mut remaining = LIMIT;
    let mut labels = Vec::with_capacity(values.len());
    for &value in &values {
        let label = display(value, digits)?;
        remaining = remaining
            .checked_sub(label.len() + 3)
            .ok_or_else(|| Diagnostic::new("LIMIT", "display"))?;
        labels.push(label);
    }
    let result = serde_json::json!({"values":values,"display":labels}).to_string();
    if result.len() > LIMIT {
        return Err(Diagnostic::new("LIMIT", "result"));
    }
    Ok(result)
}

pub fn worker() -> Result<String, Diagnostic> {
    let input = read_limited(std::io::stdin(), "measurement")?;
    calculate(serde_json::from_slice(&input).map_err(|_| Diagnostic::new("JSON", "measurement"))?)
}

#[cfg(not(target_os = "wasi"))]
pub fn files(args: &[String]) -> Result<String, Diagnostic> {
    if !(3..=258).contains(&args.len()) {
        return Err(Diagnostic::new("ARGUMENT", "mean COLUMN DIGITS FILE..."));
    }
    let column = args[0]
        .parse()
        .map_err(|_| Diagnostic::new("TABLE_COLUMN", "column"))?;
    let digits = args[1]
        .parse()
        .map_err(|_| Diagnostic::new("DISPLAY_DIGITS", "digits"))?;
    let mut tables = Vec::new();
    let mut remaining = LIMIT;
    for path in &args[2..] {
        let file = std::fs::File::open(path).map_err(|_| Diagnostic::new("IO", path))?;
        let bytes = read_limited(file, path)?;
        remaining = remaining
            .checked_sub(bytes.len())
            .ok_or_else(|| Diagnostic::new("LIMIT", "tables"))?;
        tables.push(String::from_utf8(bytes).map_err(|_| Diagnostic::new("UTF8", path))?);
    }
    calculate(Request {
        tables,
        column,
        digits,
    })
}

//! Headerless UTF-8 tables (STR-014, STR-015, IO-010). Cell contents, including
//! a leading U+FEFF and embedded line endings, are never normalized.
use onm_core::Diagnostic;
use std::io::{Read, Write};

pub type Table = Vec<Vec<String>>;

// A byte limit alone would let millions of tiny fields exhaust the heap.
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_CELLS: usize = 200_000;

fn check_delimiter(delimiter: char) -> Result<(), Diagnostic> {
    if matches!(delimiter, '"' | '\r' | '\n') {
        return Err(Diagnostic::new("TABLE_DELIMITER", "delimiter"));
    }
    Ok(())
}

fn at(code: &'static str, row: usize, column: usize) -> Diagnostic {
    Diagnostic::new(code, &format!("row={row} column={column}"))
}

fn check_width(row: usize, width: usize, expected: usize) -> Result<(), Diagnostic> {
    if width == 0 || width != expected {
        return Err(at("TABLE_COLUMNS", row, width.min(expected) + 1));
    }
    Ok(())
}

fn byte_limit() -> Diagnostic {
    Diagnostic::new("LIMIT", "table bytes")
}

/// Parse logical records separated by LF or CRLF. Diagnostics identify the
/// first offending field, counting records and columns from one.
pub fn parse(text: &str, delimiter: char) -> Result<Table, Diagnostic> {
    check_delimiter(delimiter)?;
    if text.len() > MAX_BYTES {
        return Err(byte_limit());
    }
    let mut input = text.chars().peekable();
    let mut table = Table::new();
    let mut count = 0;
    while input.peek().is_some() {
        let row = table.len() + 1;
        let mut fields = Vec::new();
        loop {
            let col = fields.len() + 1;
            if table.first().is_some_and(|first| col > first.len()) {
                return Err(at("TABLE_COLUMNS", row, col));
            }
            count += 1;
            if count > MAX_CELLS {
                return Err(Diagnostic::new("LIMIT", "table cells"));
            }
            let mut field = String::new();
            if input.next_if_eq(&'"').is_some() {
                loop {
                    match input.next() {
                        None => return Err(at("TABLE_QUOTE", row, col)),
                        Some('"') if input.next_if_eq(&'"').is_none() => break,
                        Some(c) => field.push(c),
                    }
                }
            } else {
                while let Some(c) = input.next_if(|&c| c != delimiter && c != '\n' && c != '\r') {
                    if c == '"' {
                        return Err(at("TABLE_QUOTE", row, col));
                    }
                    field.push(c);
                }
            }
            fields.push(field);
            match input.next() {
                Some(c) if c == delimiter => continue,
                Some('\r') if input.next_if_eq(&'\n').is_none() => {
                    return Err(at("TABLE_EOL", row, col));
                }
                None | Some('\n' | '\r') => break,
                _ => return Err(at("TABLE_QUOTE", row, col)),
            }
        }
        if let Some(first) = table.first() {
            check_width(row, fields.len(), first.len())?;
        }
        table.push(fields);
    }
    Ok(table)
}

fn append(output: &mut String, part: &str) -> Result<(), Diagnostic> {
    if part.len() > MAX_BYTES - output.len() {
        return Err(byte_limit());
    }
    output.push_str(part);
    Ok(())
}

/// Emit one terminator per record, even when the final field is empty.
pub fn encode(table: &[Vec<String>], delimiter: char, crlf: bool) -> Result<String, Diagnostic> {
    check_delimiter(delimiter)?;
    let width = table.first().map_or(0, Vec::len);
    let mut out = String::new();
    let separator = delimiter.to_string();
    for (row, fields) in table.iter().enumerate() {
        check_width(row + 1, fields.len(), width)?;
        if row >= MAX_CELLS / width {
            return Err(Diagnostic::new("LIMIT", "table cells"));
        }
        for (col, field) in fields.iter().enumerate() {
            if col > 0 {
                append(&mut out, &separator)?;
            }
            if field.len() > MAX_BYTES - out.len() {
                return Err(byte_limit());
            }
            if field.contains([delimiter, '"', '\r', '\n']) {
                append(&mut out, "\"")?;
                for part in field.split_inclusive('"') {
                    append(&mut out, part)?;
                    if part.ends_with('"') {
                        append(&mut out, "\"")?;
                    }
                }
                append(&mut out, "\"")?;
            } else {
                append(&mut out, field)?;
            }
        }
        append(&mut out, if crlf { "\r\n" } else { "\n" })?;
    }
    Ok(out)
}

/// Read at most one byte past the limit, even from an unbounded source.
pub fn read_csv(reader: impl Read) -> Result<Table, Diagnostic> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Diagnostic::new("IO", "read_csv"))?;
    if bytes.len() > MAX_BYTES {
        return Err(byte_limit());
    }
    let text = std::str::from_utf8(&bytes)
        .map_err(|e| Diagnostic::new("UTF8", &format!("byte={}", e.valid_up_to())))?;
    parse(text, ',')
}

/// Validate the whole table before writing. A sink error can leave a partial
/// write. The returned length counts UTF-8 bytes including record terminators.
pub fn write_csv(
    mut writer: impl Write,
    table: &[Vec<String>],
    crlf: bool,
) -> Result<u64, Diagnostic> {
    let csv = encode(table, ',', crlf)?;
    writer
        .write_all(csv.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| Diagnostic::new("IO", "write_csv"))?;
    Ok(csv.len() as u64)
}

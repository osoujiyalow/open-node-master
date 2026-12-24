//! Strict decimal conversion, arithmetic means and fixed-point display.

use crate::table::Table;
use onm_core::Diagnostic;

fn invalid(position: usize) -> Diagnostic {
    Diagnostic::new("NUM_RANGE", &position.to_string())
}

// The valid prefix is always ASCII, so the first invalid byte's offset
// is also its zero-based character position, including before a UTF-8 suffix.
fn digits(bytes: &[u8], mut pos: usize) -> Result<usize, Diagnostic> {
    let start = pos;
    while bytes.get(pos).is_some_and(u8::is_ascii_digit) {
        pos += 1;
    }
    if pos == start {
        Err(invalid(start))
    } else {
        Ok(pos)
    }
}

fn integer_prefix(bytes: &[u8], signed: bool) -> Result<usize, Diagnostic> {
    let sign = bytes.first() == Some(&b'+') || (signed && bytes.first() == Some(&b'-'));
    digits(bytes, usize::from(sign))
}

fn integer<T: std::str::FromStr>(text: &str, signed: bool) -> Result<T, Diagnostic> {
    let end = integer_prefix(text.as_bytes(), signed)?;
    if end != text.len() {
        return Err(invalid(end));
    }
    text.parse().map_err(|_| invalid(end))
}

pub fn parse_i64(text: &str) -> Result<i64, Diagnostic> {
    integer(text, true)
}

pub fn parse_u64(text: &str) -> Result<u64, Diagnostic> {
    integer(text, false)
}

pub fn parse_f64(text: &str) -> Result<f64, Diagnostic> {
    let bytes = text.as_bytes();
    let mut pos = integer_prefix(bytes, true)?;
    if bytes.get(pos) == Some(&b'.') {
        pos = digits(bytes, pos + 1)?;
    }
    let significand = &bytes[..pos];
    if matches!(bytes.get(pos), Some(b'e' | b'E')) {
        pos += 1;
        if matches!(bytes.get(pos), Some(b'+' | b'-')) {
            pos += 1;
        }
        pos = digits(bytes, pos)?;
    }
    if pos != bytes.len() {
        return Err(invalid(pos));
    }
    let value = text.parse::<f64>().map_err(|_| invalid(pos))?;
    if !value.is_finite() || (value == 0.0 && significand.iter().any(|b| matches!(b, b'1'..=b'9')))
    {
        return Err(invalid(pos));
    }
    Ok(value)
}

// Neumaier summation retains small terms across cancellation. Try unscaled
// first so tiny, representable samples survive. On intermediate overflow
// divide by a power of two so the partial sums fit without needlessly
// losing the small residual after cancellation of nearly maximal samples.
fn compensated(samples: &[f64], scale: f64, balance: bool) -> f64 {
    let mut sum = 0.0_f64;
    let mut correction = 0.0;
    let mut pos = samples.iter().filter(|v| v.is_sign_positive());
    let mut neg = samples.iter().filter(|v| v.is_sign_negative());
    for original in samples {
        let sample = if !balance {
            original
        } else if sum.is_sign_negative() {
            pos.next().or_else(|| neg.next()).unwrap_or(original)
        } else {
            neg.next().or_else(|| pos.next()).unwrap_or(original)
        };
        let term = sample / scale;
        let next = sum + term;
        correction += if sum.abs() >= term.abs() {
            (sum - next) + term
        } else {
            (term - next) + sum
        };
        sum = next;
    }
    sum + correction
}

pub fn mean(samples: &[f64]) -> Result<f64, Diagnostic> {
    if samples.is_empty() {
        return Err(Diagnostic::new("NO_SAMPLES", ""));
    }
    if let Some(index) = samples.iter().position(|v| !v.is_finite()) {
        return Err(Diagnostic::new("NON_FINITE", &index.to_string()));
    }
    let count = samples.len() as f64;
    let sum = compensated(samples, 1.0, false);
    if sum.is_finite() {
        return Ok(sum / count);
    }
    // Cancel opposite signs before scaling. Dividing a tiny residual by a
    // power of two first can round it to zero even when its mean is nonzero.
    let balanced = compensated(samples, 1.0, true);
    if balanced.is_finite() {
        return Ok(balanced / count);
    }
    let scale = samples.len().next_power_of_two() as f64;
    let result = compensated(samples, scale, false) * (scale / count);
    Ok(result.clamp(f64::MIN, f64::MAX))
}

/// Format only the visible text. Rust's fixed precision uses ties-to-even.
pub fn display(value: f64, digits: u8) -> Result<String, Diagnostic> {
    if digits > 15 {
        return Err(Diagnostic::new("DISPLAY_DIGITS", &digits.to_string()));
    }
    if !value.is_finite() {
        return Err(Diagnostic::new("NON_FINITE", ""));
    }
    Ok(format!(
        "{value:.precision$}",
        precision = usize::from(digits)
    ))
}

fn location(table: usize, row: usize, column: usize) -> String {
    format!(
        "table={} row={} column={}",
        table + 1,
        row + 1,
        column as u128 + 1
    )
}

fn validate(tables: &[Table], column: usize) -> Result<(), Diagnostic> {
    if tables.is_empty() || tables.iter().any(Vec::is_empty) {
        return Err(Diagnostic::new("NO_SAMPLES", ""));
    }
    let height = tables[0].len();
    let width = tables[0][0].len();
    for (i, table) in tables.iter().enumerate() {
        if table.len() != height {
            let at = format!("table={} row={}", i + 1, height.min(table.len()) + 1);
            return Err(Diagnostic::new("TABLE_ROWS", &at));
        }
        for (r, row) in table.iter().enumerate() {
            if row.is_empty() || row.len() != width {
                let at = location(i, r, width.min(row.len()));
                return Err(Diagnostic::new("TABLE_COLUMNS", &at));
            }
        }
    }
    if column >= width {
        return Err(Diagnostic::new("TABLE_COLUMN", &location(0, 0, column)));
    }
    Ok(())
}

fn sample(text: &str, table: usize, row: usize, column: usize) -> Result<f64, Diagnostic> {
    parse_f64(text).map_err(|mut error| {
        error.node = format!("{} position={}", location(table, row, column), error.node);
        error
    })
}

/// Mean down one zero-based column, including every row.
pub fn column_mean(table: &Table, column: usize) -> Result<f64, Diagnostic> {
    validate(std::slice::from_ref(table), column)?;
    let samples = table
        .iter()
        .enumerate()
        .map(|(r, row)| sample(&row[column], 0, r, column))
        .collect::<Result<Vec<_>, _>>()?;
    mean(&samples)
}

/// At each row, average the same zero-based column across equal-shaped tables.
pub fn column_means(tables: &[Table], column: usize) -> Result<Vec<f64>, Diagnostic> {
    validate(tables, column)?;
    let mut samples = Vec::with_capacity(tables.len());
    let mut means = Vec::with_capacity(tables[0].len());
    for row in 0..tables[0].len() {
        samples.clear();
        for (i, table) in tables.iter().enumerate() {
            samples.push(sample(&table[row][column], i, row, column)?);
        }
        means.push(mean(&samples)?);
    }
    Ok(means)
}

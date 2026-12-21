//! Scenario 7 across the UTF-8 codec, numeric conversion, reduction and display.
use onm_engine::{
    statistics::{column_mean, column_means, display, mean, parse_f64, parse_i64, parse_u64},
    table::{Table, encode, parse, read_csv, write_csv},
};
use std::io::{self, Read, Write};

fn cells<const N: usize>(rows: &[[&str; N]]) -> Table {
    rows.iter()
        .map(|row| row.iter().map(|cell| (*cell).to_owned()).collect())
        .collect()
}

#[test]
fn measurement_to_display_keeps_precision_and_rejects_incomplete_runs() {
    let table = cells(&[["0", "1.25"], ["1", "2.50"]]);
    let mut bytes = Vec::new();
    let written = write_csv(&mut bytes, &table, false).unwrap();
    assert_eq!(bytes, b"0,1.25\n1,2.50\n");
    assert_eq!(written, bytes.len() as u64);
    let measure = |data: &[u8]| column_mean(&read_csv(data)?, 1);
    let value = measure(&bytes).unwrap();
    assert_eq!(value, 1.875);
    assert_eq!(display(value, 2).unwrap(), "1.88");
    assert_eq!(value * 8., 15.);
    assert_eq!(column_mean(&table, 0).unwrap(), 0.5);
    let err = measure(b"0,1.25\n1").unwrap_err();
    assert_eq!(
        (err.code, err.node.as_str()),
        ("TABLE_COLUMNS", "row=2 column=2")
    );
    assert!(read_csv(&b""[..]).unwrap().is_empty());
    assert_eq!(measure(b"").unwrap_err().code, "NO_SAMPLES");
    for bad in ["0,1.25\n1,", "0,1.25\n1,3V", "0,1.25\n1,NaN"] {
        assert!(measure(bad.as_bytes()).is_err(), "{bad}");
    }
    assert_eq!(measure(b"0,9").unwrap(), 9.);
}

#[test]
fn csv_quote_escaping_and_exact_newlines_survive_utf8_byte_boundaries() {
    let table = cells(&[
        ["測定\n開始", "か\u{3099},が", "\"設定\""],
        ["x\r\ny", "x\ry", ""],
    ]);
    for (crlf, end) in [(false, "\n"), (true, "\r\n")] {
        let text = format!(
            "\"測定\n開始\",\"か\u{3099},が\",\"\"\"設定\"\"\"{end}\"x\r\ny\",\"x\ry\",{end}"
        );
        assert_eq!(encode(&table, ',', crlf).unwrap(), text);
        let mut out = ShortWriter::default();
        assert_eq!(
            write_csv(&mut out, &table, crlf).unwrap(),
            text.len() as u64
        );
        assert_eq!(out.0, text.as_bytes());
        let input = ByteReader(out.0.as_slice());
        assert_eq!(read_csv(input).unwrap(), table);
        let single = cells(&[["a,b"]]);
        assert_eq!(encode(&single, ',', crlf).unwrap(), format!("\"a,b\"{end}"));
        assert_eq!(parse(&format!("\"a,b\"{end}"), ',').unwrap(), single);
    }
}

struct ByteReader<'a>(&'a [u8]);

impl Read for ByteReader<'_> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let len = bytes.len().min(1);
        self.0.read(&mut bytes[..len])
    }
}

#[derive(Default)]
struct ShortWriter(Vec<u8>);

impl Write for ShortWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = bytes.len().min(2);
        self.0.extend_from_slice(&bytes[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn logical_records_and_sparse_empty_cells_round_trip() {
    let expected = cells(&[["a", "b,c"], ["d", ""]]);
    for suffix in ["", "\n", "\r\n"] {
        let csv = format!("a,\"b,c\"\r\nd,{suffix}");
        assert_eq!(parse(&csv, ',').unwrap(), expected);
        assert_eq!(read_csv(csv.as_bytes()).unwrap(), expected);
    }
    assert_eq!(encode(&expected, ',', false).unwrap(), "a,\"b,c\"\nd,\n");
    assert_eq!(parse("\n\n", ',').unwrap(), cells(&[[""], [""]]));
    assert_eq!(parse(",,", ',').unwrap(), cells(&[["", "", ""]]));
    assert_eq!(encode(&[], ',', false).unwrap(), "");
    assert!(encode(&[vec![]], ',', false).is_err());
    for delimiter in ['\t', '、', '🚀'] {
        let table = cells(&[["値", "a、b"], ["A\tB", "🚀"]]);
        let text = encode(&table, delimiter, true).unwrap();
        assert_eq!(parse(&text, delimiter).unwrap(), table);
    }
    for delimiter in ['"', '\r', '\n'] {
        assert_eq!(parse("a", delimiter).unwrap_err().code, "TABLE_DELIMITER");
        assert_eq!(
            encode(&expected, delimiter, false).unwrap_err().code,
            "TABLE_DELIMITER"
        );
    }
}

#[test]
fn malformed_csv_reports_logical_record_and_column_before_writing() {
    for (text, code, cell) in [
        ("\"a\nb\",c\r\nd", "TABLE_COLUMNS", "row=2 column=2"),
        ("a,b\nc,d,e", "TABLE_COLUMNS", "row=2 column=3"),
        ("a,b\nc,\"unclosed", "TABLE_QUOTE", "row=2 column=2"),
        ("a,b\nc,\"x\"y", "TABLE_QUOTE", "row=2 column=2"),
        ("a,b\nc,x\"y", "TABLE_QUOTE", "row=2 column=2"),
        ("a,b\rc,d", "TABLE_EOL", "row=1 column=2"),
    ] {
        let err = read_csv(text.as_bytes()).unwrap_err();
        assert_eq!((err.code, err.node.as_str()), (code, cell), "{text:?}");
    }
    let mut output = vec![];
    let ragged = vec![vec!["a".to_owned(), "b".to_owned()], vec!["c".to_owned()]];
    assert_eq!(
        write_csv(&mut output, &ragged, true).unwrap_err().code,
        "TABLE_COLUMNS"
    );
    assert!(output.is_empty());
    let err = read_csv(&b"a,b\n\xff"[..]).unwrap_err();
    assert_eq!((err.code, err.node.as_str()), ("UTF8", "byte=4"));
}

#[test]
fn io_failures_do_not_report_success_or_return_a_partial_record() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("unavailable"))
        }
    }
    let err = read_csv(b"a,b\n".as_slice().chain(Broken)).unwrap_err();
    assert_eq!(err.code, "IO");
    let mut tiny = [0u8; 1];
    let err = write_csv(&mut tiny[..], &cells(&[["測定"]]), false).unwrap_err();
    assert_eq!(err.code, "IO");
}

#[test]
fn decimal_parsers_require_complete_ascii_tokens_and_preserve_integer_limits() {
    assert_eq!(parse_i64("-9223372036854775808").unwrap(), i64::MIN);
    assert_eq!(parse_i64("+9223372036854775807").unwrap(), i64::MAX);
    assert_eq!(parse_u64("+18446744073709551615").unwrap(), u64::MAX);
    assert!(parse_i64("-9223372036854775809").is_err());
    assert!(parse_i64("9223372036854775808").is_err());
    assert!(parse_u64("18446744073709551616").is_err());
    for invalid in ["-1", "-0", "-00"] {
        assert!(parse_u64(invalid).is_err());
    }
    assert_eq!(parse_i64("12V").unwrap_err().node, "2");
    assert_eq!(parse_f64("-1.25e2").unwrap(), -125.);
    assert_eq!(parse_f64("+12.5E-1").unwrap(), 1.25);
    for invalid in ["", "+", " 1", "1 ", "１", "1,000", "1_000", "0x10", "12V"] {
        assert!(parse_f64(invalid).is_err(), "{invalid:?}");
        assert!(parse_i64(invalid).is_err(), "{invalid:?}");
        assert!(parse_u64(invalid).is_err(), "{invalid:?}");
    }
    for invalid in [
        ".5", "1.", "1.e2", "1e", "1e+", "1e9999", "NaN", "inf", "-Inf",
    ] {
        assert!(parse_f64(invalid).is_err(), "{invalid:?}");
    }
    for real in ["1.0", "1e+2"] {
        assert!(parse_i64(real).is_err());
        assert!(parse_u64(real).is_err());
    }
}

#[test]
fn mean_and_ties_to_even_display_reject_invalid_settings_and_values() {
    assert_eq!(mean(&[1., 2., 6.]).unwrap(), 3.);
    assert_eq!(mean(&[5.]).unwrap(), 5.);
    assert_eq!(mean(&[f64::MAX, f64::MAX]).unwrap(), f64::MAX);
    let residual = mean(&[1e308, 1e308, -1e308, -1e308, 1e-20]).unwrap();
    assert!((residual - 2e-21).abs() < 1e-36);
    assert_eq!(mean(&[1e20, 3., -1e20]).unwrap(), 1.);
    assert!(mean(&[]).is_err());
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(mean(&[2., n, 6.]).is_err());
        assert!(display(n, 2).is_err());
    }
    assert_eq!(display(1.125, 2).unwrap(), "1.12");
    assert_eq!(display(1.125, 4).unwrap(), "1.1250");
    assert_eq!(display(-1.375, 2).unwrap(), "-1.38");
    assert_eq!(display(2.5, 0).unwrap(), "2");
    assert_eq!(display(0., 15).unwrap(), "0.000000000000000");
    assert_eq!(display(0., 16).unwrap_err().code, "DISPLAY_DIGITS");
    assert_eq!(display(0., 2).unwrap(), "0.00");
}

#[test]
fn multi_table_means_preserve_row_order_and_reject_invalid_inputs_atomically() {
    let a = parse("測定,1\n終了,5", ',').unwrap();
    let b = parse("測定,3\n終了,7", ',').unwrap();
    assert_eq!(column_means(&[a.clone(), b.clone()], 1).unwrap(), [2., 6.]);
    assert_eq!(column_means(&[], 1).unwrap_err().code, "NO_SAMPLES");
    assert_eq!(
        column_mean(&a, 2).unwrap_err().node,
        "table=1 row=1 column=3"
    );
    assert!(column_mean(&a, usize::MAX).is_err());
    for (bad, code, location) in [
        ("測定,3", "TABLE_ROWS", "table=2 row=2"),
        (
            "測定,3,4\n終了,7,8",
            "TABLE_COLUMNS",
            "table=2 row=1 column=3",
        ),
        (
            "測定,3\n終了,7V",
            "NUM_RANGE",
            "table=2 row=2 column=2 position=1",
        ),
        (
            "測定,3\n終了,",
            "NUM_RANGE",
            "table=2 row=2 column=2 position=0",
        ),
        ("", "NO_SAMPLES", ""),
    ] {
        let other = parse(bad, ',').unwrap();
        let err = column_means(&[a.clone(), other], 1).unwrap_err();
        assert_eq!((err.code, err.node.as_str()), (code, location), "{bad:?}");
    }
    assert_eq!(column_means(&[b], 1).unwrap(), [3., 7.]);
}

#[test]
fn file_limit_applies_before_parsing_and_counts_encoded_bytes() {
    const LIMIT: usize = 8 * 1024 * 1024;
    let mut source = io::repeat(b'x').take((LIMIT + 10) as u64);
    assert_eq!(read_csv(&mut source).unwrap_err().code, "LIMIT");
    assert_eq!(source.limit(), 9);
    let mut output = vec![];
    let oversized = vec![vec!["あ".repeat(LIMIT / 3)]];
    // Two spare bytes remain for CRLF, but adding a comma forces quotes.
    assert_eq!(encode(&oversized, ',', true).unwrap().len(), LIMIT);
    let mut escaped = oversized;
    escaped[0][0].push(',');
    assert_eq!(
        write_csv(&mut output, &escaped, false).unwrap_err().code,
        "LIMIT"
    );
    assert!(output.is_empty());
}

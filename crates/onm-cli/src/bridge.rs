//! Measurement exchange. Parsing and conversion never execute a project.
use onm_core::{Diagnostic, Graph, Kind, Node, Numeric, Op, Project, Value, Vector};
use serde::Serialize;
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T, Diagnostic>;
const HEADER: &str = "task,channel,index,time_ms,value,unit";
const EXTRA: &str = ",dtype,start_utc";
fn bad(row: usize, key: &str) -> Diagnostic {
    Diagnostic::new("BRIDGE", &format!("#{row} {key}"))
}
fn delimiter(fmt: &str) -> Result<char> {
    match fmt {
        "csv" => Ok(','),
        "tsv" => Ok('\t'),
        _ => Err(Diagnostic::new("UNSUPPORTED", fmt)),
    }
}

// f64::to_string chooses the shortest round-tripping decimal, which may
// differ from the actual integer (for example, near u64::MAX).
fn decimal(value: f64) -> String {
    if value.abs() >= (1_u64 << 53) as f64 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

// Compare the normalized decimal digits before accepting a large integer.
// A magnitude cutoff alone would reject representable integers such as 2^64.
// Fractions follow normal f64 rounding. The only scale conversion is s to ms.
fn measurement(raw: &str, row: usize, field: &str, seconds: bool) -> Result<f64> {
    let raw = raw.trim();
    let value = raw.parse::<f64>().map_err(|_| bad(row, field))?;
    let value = if seconds { value * 1000. } else { value };
    if !value.is_finite() {
        return Err(bad(row, field));
    }
    if value.abs() < (1_u64 << 53) as f64 {
        return Ok(value);
    }
    let unsigned = raw.trim_start_matches(['+', '-']);
    let (mantissa, exponent) = match unsigned.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().map_err(|_| bad(row, field))?),
        None => (unsigned, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{whole}{fraction}");
    let digits = digits.trim_start_matches('0');
    let significant = digits.trim_end_matches('0');
    let zeros =
        i64::from(exponent) - fraction.len() as i64 + (digits.len() - significant.len()) as i64;
    if zeros >= 0 {
        let exact = decimal(value.abs());
        let extra = if seconds { 3 } else { 0 };
        if exact.trim_end_matches('0') != significant
            || exact.len() as i64 != significant.len() as i64 + zeros + extra
        {
            return Err(Diagnostic::new("PRECISION", &format!("#{row} {field}")));
        }
    }
    Ok(value)
}

// Strict quoted records with escaped quotes and embedded line endings.
fn records(
    text: &str,
    sep: char,
    mut accept: impl FnMut(usize, &[String]) -> Result<()>,
) -> Result<()> {
    let mut chars = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .chars()
        .peekable();
    let mut row = 1;
    while chars.peek().is_some() {
        let mut cells = vec![];
        loop {
            if cells.len() >= 65 {
                return Err(bad(row, "columns"));
            }
            let mut cell = String::new();
            if chars.next_if_eq(&'"').is_some() {
                loop {
                    match chars.next() {
                        None => return Err(bad(row, "quote")),
                        Some('"') if chars.next_if_eq(&'"').is_none() => break,
                        Some(c) => cell.push(c),
                    }
                }
            } else {
                while let Some(c) = chars.next_if(|c| *c != sep && *c != '\r' && *c != '\n') {
                    if c == '"' {
                        return Err(bad(row, "quote"));
                    }
                    cell.push(c)
                }
            }
            cells.push(cell);
            match chars.next() {
                Some(c) if c == sep => continue,
                Some('\r') => {
                    chars.next_if_eq(&'\n');
                }
                None | Some('\n') => {}
                _ => return Err(bad(row, "quote")),
            }
            break;
        }
        accept(row, &cells)?;
        row += 1;
    }
    Ok(())
}
#[derive(Serialize, serde::Deserialize)]
struct Series {
    task: String,
    channel: String,
    unit: String,
    dtype: String,
    start_utc: String,
    #[serde(skip)]
    times: Vec<f64>,
    #[serde(skip)]
    values: Vec<String>,
}
fn kind(s: &str, row: usize) -> Result<Kind> {
    serde_json::from_value(Json::String(s.into())).map_err(|_| bad(row, "dtype"))
}
impl Series {
    fn payload(&self) -> Result<Value> {
        let dtype = kind(&self.dtype, 0)?;
        if dtype == Kind::F64 {
            return Ok(Value::Array(
                self.values
                    .iter()
                    .map(|s| s.parse().map_err(|_| bad(0, "value")))
                    .collect::<Result<_>>()?,
            ));
        }
        Ok(Value::Vector(Vector {
            dtype,
            values: self.values.clone(),
        }))
    }
    fn add(&mut self, row: usize, time: f64, v: &str) -> Result<()> {
        if !time.is_finite() || self.times.last().is_some_and(|last| *last >= time) {
            return Err(bad(row, "time_ms"));
        }
        let v = v.trim();
        let kind = kind(&self.dtype, row)?;
        let n = if kind == Kind::F64 {
            decimal(measurement(v, row, "value", false)?)
        } else {
            match kind.parse(v).map_err(|_| bad(row, "value"))? {
                Numeric::Int(n) => n.to_string(),
                Numeric::Float(x) => (x as f32).to_string(),
            }
        };
        self.times.push(time);
        self.values.push(n);
        Ok(())
    }
    fn info(&self) -> Json {
        let mut info = json!(self);
        let step = self.times.get(1).map(|v| v - self.times[0]).filter(|dt| {
            dt.is_finite()
                && self
                    .times
                    .windows(2)
                    .all(|w| ((w[1] - w[0]) - dt).abs() <= dt * 1e-9)
        });
        info["count"] = json!(self.values.len());
        info["first_ms"] = json!(self.times[0]);
        info["last_ms"] = json!(self.times.last());
        info["interval_ms"] = json!(step);
        info
    }
}
fn label(s: &str, row: usize) -> Result<()> {
    if s.len() > 256
        || s.chars().any(char::is_control)
        || s.trim_start().starts_with(['=', '+', '-', '@'])
    {
        return Err(bad(row, "label"));
    }
    Ok(())
}
struct Table(Vec<Series>);
impl Table {
    fn read(fmt: &str, bytes: &[u8]) -> Result<Self> {
        if fmt == "onm" {
            let p = Project::read(bytes)?;
            let meta = p
                .layout
                .get("bridge")
                .ok_or_else(|| bad(0, "layout.bridge"))?;
            let mut data: Vec<Series> =
                serde_json::from_value(meta["channels"].clone()).map_err(|_| bad(0, "channels"))?;
            if data.is_empty() || data.len() > 64 {
                return Err(bad(0, "channels"));
            }
            let mut arrays = BTreeMap::new();
            for n in &p.graph.nodes {
                if arrays.insert(&n.id, &n.op).is_some() {
                    return Err(bad(0, "duplicate ID"));
                }
            }
            let values = |id: String| match arrays.get(&id) {
                Some(Op::Constant(Value::Array(a))) => Ok(a.clone()),
                _ => Err(bad(0, &id)),
            };
            for (i, s) in data.iter_mut().enumerate() {
                for field in [&s.task, &s.channel, &s.unit, &s.start_utc, &s.dtype] {
                    label(field, 0)?
                }
                let dtype = kind(&s.dtype, 0)?;
                s.times = values(format!("time{i}"))?;
                s.values = match arrays.get(&format!("value{i}")) {
                    Some(Op::Constant(Value::Vector(v))) if v.dtype == dtype => {
                        // Validate before interpolating numeric fields into CSV.
                        for raw in &v.values {
                            dtype.parse(raw).map_err(|_| bad(0, "value"))?;
                        }
                        v.values.clone()
                    }
                    // Phase 10 wrote narrow integer series as ordinary arrays.
                    Some(Op::Constant(Value::Array(a)))
                        if matches!(
                            dtype,
                            Kind::F64 | Kind::I16 | Kind::U16 | Kind::I32 | Kind::U32
                        ) =>
                    {
                        a.iter().copied().map(decimal).collect()
                    }
                    _ => return Err(bad(0, "dtype")),
                };
                if s.times.is_empty() || s.times.len() != s.values.len() {
                    return Err(bad(0, "length"));
                }
            }
            // Apply identical index, time and type checks to edited graph constants.
            return Self::read("csv", &Self(data).export("csv")?);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| Diagnostic::new("UTF8", "bridge"))?;
        let mut out: Vec<Series> = vec![];
        let mut keys = BTreeMap::new();
        let mut width = 0;
        let mut long = false;
        let mut seconds = false;
        let mut total = 0;
        records(text, delimiter(fmt)?, |row, c| {
            if row == 1 {
                width = c.len();
                let h = c.join(",");
                long =
                    (width == 6 && h == HEADER) || (width == 8 && h == format!("{HEADER}{EXTRA}"));
                if long {
                    return Ok(());
                }
                seconds = match c[0].as_str() {
                    "time_ms" => false,
                    "time_s" => true,
                    _ => return Err(bad(1, "time_ms / time_s")),
                };
                if width < 2 {
                    return Err(bad(1, "columns"));
                }
                for field in &c[1..] {
                    let (ch, u) = field
                        .strip_suffix(']')
                        .and_then(|s| s.rsplit_once(" ["))
                        .unwrap_or((field, ""));
                    label(ch, row)?;
                    label(u, row)?;
                    if ch.trim().is_empty() || out.iter().any(|s| s.channel == ch) {
                        return Err(bad(row, "channel"));
                    }
                    out.push(Series {
                        task: "0".into(),
                        channel: ch.into(),
                        unit: u.into(),
                        dtype: "f64".into(),
                        start_utc: String::new(),
                        times: vec![],
                        values: vec![],
                    });
                }
                return Ok(());
            }
            if c.len() != width {
                return Err(bad(row, "columns"));
            }
            total += if long { 1 } else { width - 1 };
            if total > 100000 {
                return Err(Diagnostic::new("LIMIT", "100000"));
            }
            let time =
                |s: &str| measurement(s, row, if seconds { "time_s" } else { "time_ms" }, seconds);
            if long {
                let (dtype, start) = if width == 8 {
                    (c[6].as_str(), c[7].as_str())
                } else {
                    ("f64", "")
                };
                for field in [c[0].as_str(), &c[1], &c[5], start] {
                    label(field, row)?
                }
                if c[0].trim().is_empty() || c[1].trim().is_empty() {
                    return Err(bad(row, "task/channel"));
                }
                let i = *keys
                    .entry((c[0].clone(), c[1].clone()))
                    .or_insert(out.len());
                if i >= 64 {
                    return Err(bad(row, "channels"));
                }
                if i == out.len() {
                    out.push(Series {
                        task: c[0].clone(),
                        channel: c[1].clone(),
                        unit: c[5].clone(),
                        dtype: dtype.into(),
                        start_utc: start.into(),
                        times: vec![],
                        values: vec![],
                    });
                }
                let s = &mut out[i];
                if s.dtype != dtype || s.start_utc != start || s.unit != c[5] {
                    return Err(bad(row, "metadata"));
                }
                if c[2].parse::<usize>().ok() != Some(s.values.len()) {
                    return Err(bad(row, "index"));
                }
                s.add(row, time(&c[3])?, &c[4])?;
            } else {
                let t = time(&c[0])?;
                for (s, v) in out.iter_mut().zip(&c[1..]) {
                    s.add(row, t, v)?
                }
            }
            Ok(())
        })?;
        if total == 0 {
            return Err(bad(1, "empty"));
        }
        Ok(Self(out))
    }
    fn report(&self) -> Json {
        json!({"channels":self.0.iter().map(Series::info).collect::<Vec<_>>()})
    }
    fn project(&self) -> Result<Project> {
        let mut nodes = vec![];
        for (i, s) in self.0.iter().enumerate() {
            for (key, unit, values) in [
                ("time", "ms", Value::Array(s.times.clone())),
                ("value", s.unit.as_str(), s.payload()?),
            ] {
                let id = format!("{key}{i}");
                let label = format!("{} · {} [{}]", s.task, s.channel, unit);
                nodes.push(Node {
                    id: id.clone(),
                    label: label.clone(),
                    op: Op::Constant(values),
                    inputs: vec![],
                    after: vec![],
                });
                nodes.push(Node {
                    id: format!("show_{id}"),
                    label,
                    op: Op::Display,
                    inputs: vec![id],
                    after: vec![],
                });
            }
        }
        let mut p = Project {
            schema_version: 2,
            graph: Graph { nodes },
            subgraphs: vec![],
            layout: Default::default(),
        };
        p.layout.insert("bridge".into(), self.report());
        onm_core::validate_project(&p)?;
        Ok(p)
    }
    fn export(&self, fmt: &str) -> Result<Vec<u8>> {
        if fmt == "onm" {
            return crate::encode(&self.project()?);
        }
        let sep = delimiter(fmt)?;
        let quote = |s: &str| {
            if s.contains([sep, '"']) {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.into()
            }
        };
        let extra = self
            .0
            .iter()
            .any(|s| s.dtype != "f64" || !s.start_utc.is_empty());
        let mut text = format!("{HEADER}{}\r\n", if extra { EXTRA } else { "" })
            .replace(',', &sep.to_string());
        for s in &self.0 {
            let suffix = if extra {
                format!("{sep}{}{sep}{}", s.dtype, quote(&s.start_utc))
            } else {
                String::new()
            };
            let (task, ch, u) = (quote(&s.task), quote(&s.channel), quote(&s.unit));
            for (i, (t, v)) in s.times.iter().zip(&s.values).enumerate() {
                use std::fmt::Write;
                let t = decimal(*t);
                write!(
                    text,
                    "{task}{sep}{ch}{sep}{i}{sep}{t}{sep}{v}{sep}{u}{suffix}\r\n"
                )
                .unwrap();
                if text.len() > crate::LIMIT {
                    return Err(Diagnostic::new("LIMIT", "bridge"));
                }
            }
        }
        Ok(text.into_bytes())
    }
}
pub fn worker(fmt: &str, target: &str) -> Result<()> {
    let table = Table::read(fmt, &crate::read_limited(std::io::stdin(), "bridge")?)?;
    let mut report = table.report();
    if target != "inspect" {
        report["document"] =
            Json::String(String::from_utf8(table.export(target)?).map_err(|_| bad(0, "UTF8"))?);
    }
    println!("{report}");
    Ok(())
}
#[cfg(not(target_os = "wasi"))]
pub fn native(args: &[String]) -> Result<()> {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    let (fmt, input, output) = match words.as_slice() {
        ["inspect", fmt, input] => (*fmt, *input, None),
        ["convert", fmt, input, target, path] => (*fmt, *input, Some((*target, *path))),
        _ => return Err(Diagnostic::new("ARGUMENT", "bridge")),
    };
    let file = std::fs::File::open(input).map_err(|_| Diagnostic::new("IO", input))?;
    let table = Table::read(fmt, &crate::read_limited(file, input)?)?;
    if let Some((target, path)) = output {
        crate::write_new(path, &table.export(target)?)?;
    }
    println!("{}", table.report());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quoted_records() {
        let mut rows = vec![];
        records("a,\"b,c\"\r\n\"h\ni\",\"x\"\"y\"", ',', |_, c| {
            rows.push(c.to_vec());
            Ok(())
        })
        .unwrap();
        assert_eq!(rows, [["a", "b,c"], ["h\ni", "x\"y"]]);
    }
    #[test]
    fn invalid_inputs() {
        for raw in [
            "",
            "time_ms,x\n2,NaN",
            "time_ms,x\n1,2\n1,3",
            "time_ms,x\n1",
            "time_ms,x\n1,\"2",
            "time_ms,x,x\n1,2,3",
            "time_s,=CMD\n0,3",
            "task,channel,index,time_ms,value,unit\n0,x,1,3,4,V",
        ] {
            assert!(Table::read("csv", raw.as_bytes()).is_err(), "{raw}");
        }
        assert!(Table::read("csv", &[0xff]).is_err());
    }
    #[test]
    fn synchronized() {
        let t = Table::read(
            "csv",
            include_bytes!("../../../examples/bridge/synchronized.csv"),
        )
        .unwrap();
        assert_eq!(t.0[0].times.len(), 400);
        assert_eq!(t.0[1].times.len(), 200);
        let p = t.project().unwrap();
        let r = onm_engine::run_project(&p, 1).unwrap();
        assert_eq!(r.outputs["show_value0"], t.0[0].payload().unwrap());
        for fmt in ["csv", "tsv", "onm"] {
            let u = Table::read(fmt, &t.export(fmt).unwrap()).unwrap();
            assert_eq!(t.report(), u.report());
            for (a, b) in t.0.iter().zip(u.0) {
                assert_eq!(a.values, b.values);
                assert_eq!(a.times, b.times);
            }
        }
    }
    #[test]
    fn typed_roundtrip() {
        let bytes = include_bytes!("../../../examples/bridge/typed.csv");
        let t = Table::read("csv", bytes).unwrap();
        let u = Table::read("onm", &t.export("onm").unwrap()).unwrap();
        assert_eq!(t.export("csv").unwrap(), u.export("csv").unwrap());
        assert!(
            Table::read(
                "csv",
                String::from_utf8_lossy(bytes)
                    .replace(",1,mV", ",32768,mV")
                    .as_bytes()
            )
            .is_err()
        );
    }
    #[test]
    fn rejects_inexact_integers_before_publication() {
        for literal in [
            "9007199254740993",
            "-9007199254740993.0",
            "+9.007199254740993e15",
            "000900719925474099300E-2",
            "18446744073709551615",
            "1e100",
        ] {
            for (fmt, text, field) in [
                ("csv", format!("time_ms,x\n1,{literal}"), "value"),
                ("tsv", format!("time_s\tx\n{literal}\t1"), "time_s"),
                ("csv", format!("{HEADER}\n0,x,0,{literal},0,V"), "time_ms"),
                (
                    "csv",
                    format!("{HEADER}{EXTRA}\n0,x,0,0,{literal},V,f64,"),
                    "value",
                ),
            ] {
                let err = Table::read(fmt, text.as_bytes()).err().expect("inexact");
                assert_eq!(err.code, "PRECISION");
                assert_eq!(err.node, format!("#2 {field}"));
            }
        }
        // Exact integer seconds can still lose units in the millisecond conversion.
        assert_eq!(
            measurement("9007199254740991", 2, "time_s", true)
                .unwrap_err()
                .code,
            "PRECISION"
        );
    }

    #[test]
    fn exact_large_integers_and_fractional_series_round_trip() {
        let text = "time_ms,x\n0,0.1\n1,9007199254740991\n2,9007199254740992\n3,-9007199254740994.00\n4,1.8446744073709551616e19\n5,1.25e-15";
        let t = Table::read("csv", text.as_bytes()).unwrap();
        let expected = [
            0.1,
            9007199254740991.,
            9007199254740992.,
            -9007199254740994.,
            18446744073709551616.,
            1.25e-15,
        ];
        assert_eq!(t.0[0].payload().unwrap(), Value::Array(expected.to_vec()));
        for fmt in ["csv", "tsv", "onm"] {
            let u = Table::read(fmt, &t.export(fmt).unwrap()).unwrap();
            assert_eq!(u.0[0].payload().unwrap(), Value::Array(expected.to_vec()));
        }
    }

    #[test]
    fn wide_bom() {
        let t = Table::read("tsv", "\u{feff}time_s\t電圧 [mV]\n0\t1\n0.5\t2".as_bytes()).unwrap();
        assert_eq!(t.0[0].times, [0., 500.]);
        assert_eq!(t.0[0].unit, "mV");
    }
}

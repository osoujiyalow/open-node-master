use onm_core::{Diagnostic, Kind::*, Numeric, Project, Rounding::*, Value};
use onm_engine::run_project;

fn execute(nodes: &str) -> Result<Value, Diagnostic> {
    let text = format!(
        r#"{{"schema_version":2,"graph":{{"nodes":[{nodes},{{"id":"out","op":"display","inputs":["x"]}}]}},"layout":{{}},"subgraphs":[]}}"#
    );
    let p = Project::read(text.as_bytes())?;
    Ok(run_project(&p, 2)?.outputs.remove("out").unwrap())
}
fn op(a: &str, x: &str, b: &str, y: &str, op: &str) -> Result<Value, Diagnostic> {
    execute(&format!(
        r#"{{"id":"a","op":{{"constant":{{"dtype":"{a}","value":"{x}"}}}}}},
    {{"id":"b","op":{{"constant":{{"dtype":"{b}","value":"{y}"}}}}}},
    {{"id":"x","op":"{op}","inputs":["a","b"]}}"#
    ))
}
#[test]
fn boundaries() {
    for (k, lo, hi) in [
        (I8, -128, 127),
        (U8, 0, 255),
        (I16, -32768, 32767),
        (U16, 0, 65535),
        (I32, i32::MIN as i128, i32::MAX as i128),
        (U32, 0, u32::MAX as i128),
        (I64, i64::MIN as i128, i64::MAX as i128),
        (U64, 0, u64::MAX as i128),
    ] {
        for n in [lo, hi] {
            let v = k.convert(Numeric::Int(n), Exact).unwrap();
            assert!(matches!(v.numeric(),Ok(Numeric::Int(i)) if i==n));
        }
        for n in [lo - 1, hi + 1] {
            assert!(k.parse(&n.to_string()).is_err());
            assert_eq!(k.convert(Numeric::Int(n), NearestEven), Err("NUM_RANGE"));
        }
    }
}
#[test]
fn common_types_and_arithmetic() {
    assert_eq!(
        op("i8", "-1", "u8", "255", "add").unwrap(),
        I16.convert(Numeric::Int(254), Exact).unwrap()
    );
    assert_eq!(
        op("i32", "7", "i32", "2", "divide").unwrap(),
        Value::Number(3.5)
    );
    assert_eq!(
        op("f32", "1.25", "i32", "2", "multiply").unwrap(),
        Value::Number(2.5)
    );
    assert_eq!(
        op(
            "u64",
            "9007199254740993",
            "u64",
            "9007199254740992",
            "greater"
        )
        .unwrap(),
        Value::Bool(true)
    );
    assert_eq!(
        op("u64", "18446744073709551615", "u8", "1", "subtract").unwrap(),
        U64.convert(Numeric::Int(18446744073709551614), Exact)
            .unwrap()
    );
}
#[test]
fn no_lossy_implicit_cast_or_wrap() {
    for (k, x, y, f) in [
        ("i8", "127", "1", "add"),
        ("u8", "0", "1", "subtract"),
        ("u8", "255", "1", "add"),
        (
            "u64",
            "18446744073709551615",
            "18446744073709551615",
            "multiply",
        ),
    ] {
        assert_eq!(op(k, x, k, y, f).unwrap_err().code, "NUM_RANGE");
    }
    assert_eq!(
        op("i64", "1", "u64", "1", "add").unwrap_err().code,
        "PROMOTION"
    );
    assert_eq!(
        op("i64", "1", "i8", "1", "divide").unwrap_err().code,
        "PROMOTION"
    );
    assert_eq!(
        op("f32", "2", "f32", "-0", "divide").unwrap_err().code,
        "DIV_ZERO"
    );
}
#[test]
fn explicit_cast_and_single_precision() {
    assert_eq!(F32.convert(Numeric::Int(16777217), Exact), Err("INEXACT"));
    let x = F32.convert(Numeric::Int(16777217), NearestEven).unwrap();
    assert!(matches!(x.numeric(),Ok(Numeric::Float(n)) if n==16777216.0));
    assert!(matches!(F32.parse("-0.0"),Ok(Numeric::Float(n)) if n.is_sign_negative()));
    assert!(matches!(F32.parse("1e-45"),Ok(Numeric::Float(n)) if n>0.0));
    assert!(F32.parse("1e39").is_err());
    assert!(F32.parse("NaN").is_err());
    assert_eq!(
        F64.convert(Numeric::Int(u64::MAX as i128), Exact),
        Err("INEXACT")
    );
    assert_eq!(I8.convert(Numeric::Float(2.5), Exact), Err("INEXACT"));
    assert_eq!(
        I8.convert(Numeric::Float(127.5), NearestEven),
        Err("NUM_RANGE")
    );
    let p = Project::read(include_bytes!("../../../examples/numeric.onm")).unwrap();
    let r = run_project(&p, 1).unwrap();
    assert_eq!(
        r.outputs["rounded"],
        I8.convert(Numeric::Int(2), Exact).unwrap()
    );
}
#[test]
fn typed_vector_operations() {
    let prefix =
        r#"{"id":"v","op":{"constant":{"dtype":"u64","values":["9007199254740993","2"]}}},"#;
    let val = |n| U64.convert(Numeric::Int(n), Exact).unwrap();
    assert_eq!(
        execute(&format!(
            r#"{prefix}{{"id":"x","op":"sum","inputs":["v"]}}"#
        ))
        .unwrap(),
        val(9007199254740995)
    );
    assert_eq!(execute(&format!(r#"{prefix}{{"id":"i","op":{{"constant":0}}}},{{"id":"x","op":"index","inputs":["v","i"]}}"#)).unwrap(),val(9007199254740993));
}

//! TYP-010. Interpret names lexically, without resolving files on the host.
use onm_core::PathStyle::{Posix, Windows};
use onm_core::{
    Diagnostic, Graph, Node, Op, PathStyle, Project, Subgraph, Type, Value, validate_project,
};
use onm_engine::run_project;

const EXAMPLE: &str = include_str!("../../../examples/path.onm");

fn sample() -> Project {
    Project::read(EXAMPLE.as_bytes()).unwrap()
}

fn node<'a>(p: &'a mut Project, id: &str) -> &'a mut Node {
    p.graph.nodes.iter_mut().find(|n| n.id == id).unwrap()
}

fn project(style: PathStyle, text: &str) -> Project {
    let mut p = sample();
    node(&mut p, "rel_text").op = Op::Constant(Value::Text(text.into()));
    node(&mut p, "rel").op = Op::Path { style };
    p
}

fn path(style: PathStyle, text: &str, absolute: bool) -> Value {
    Value::Path {
        style,
        text: text.into(),
        absolute,
    }
}

#[test]
fn relative_absolute_and_windows_paths_round_trip_in_one_graph() {
    let bytes = sample().to_v2_bytes().unwrap();
    let p = Project::read(&bytes).unwrap();
    assert_eq!(p.to_v2_bytes().unwrap(), bytes);
    for jobs in [1, 4] {
        let out = run_project(&p, jobs).unwrap().outputs;
        assert_eq!(out["relative"], path(Posix, "../data", false));
        assert_eq!(out["absolute"], path(Posix, "/data", true));
        assert_eq!(out["windows"], path(Windows, r"C:\計測\..\data", true));
        assert_eq!(out["windows"].ty(), Type::Path);
    }
}

#[test]
fn interpretation_uses_the_requested_style_and_preserves_every_character() {
    for (text, posix, windows) in [
        ("/", true, false),
        ("/data", true, false),
        ("//server/share", true, true),
        (r"\\server\share\..\測定", false, true),
        (r"\\server", false, false),
        (r"\\?\C:\data", false, true),
        (r"\\?\C:data", false, false),
        (r"\\?\UNC\server\share", false, true),
        (r"\\?\UNC\server", false, false),
        (r"\root", false, false),
        (r"C:\", false, true),
        ("z:/data", false, true),
        (r"A:..\測定", false, false),
        ("C:", false, false),
        ("1:/data", false, false),
        ("Ｃ:/data", false, false),
        (" ..//../計測/か\u{3099}😀 ", false, false),
        (" /data", false, false),
        (" ", false, false),
        ("/a//b/.././c/", true, false),
    ] {
        for (style, absolute) in [(Posix, posix), (Windows, windows)] {
            let out = run_project(&project(style, text), 1).unwrap().outputs;
            assert_eq!(
                out["relative"],
                path(style, text, absolute),
                "{style:?} {text:?}"
            );
        }
    }
}

#[test]
fn empty_and_nul_inputs_are_runtime_errors_in_either_style() {
    for style in [Posix, Windows] {
        for text in ["", "\0", "/data\0", "C:\\a\0b", "計\0測"] {
            let p = project(style, text);
            validate_project(&p).unwrap();
            assert_eq!(
                run_project(&p, 4).unwrap_err(),
                Diagnostic::new("PATH_INVALID", "rel")
            );
        }
    }
}

#[test]
fn select_retains_the_style_and_absolute_flag_of_the_chosen_path() {
    let mut p = sample();
    p.graph.nodes.push(Node {
        id: "flag".into(),
        label: String::new(),
        op: Op::Constant(Value::Bool(false)),
        inputs: vec![],
        after: vec![],
    });
    p.graph.nodes.push(Node {
        id: "choose".into(),
        label: String::new(),
        op: Op::Select,
        inputs: vec!["flag".into(), "rel".into(), "win".into()],
        after: vec![],
    });
    node(&mut p, "relative").inputs = vec!["choose".into()];
    for (flag, expected) in [
        (false, path(Windows, r"C:\計測\..\data", true)),
        (true, path(Posix, "../data", false)),
    ] {
        node(&mut p, "flag").op = Op::Constant(Value::Bool(flag));
        assert_eq!(run_project(&p, 4).unwrap().outputs["relative"], expected);
    }
}

#[test]
fn one_text_input_and_an_explicit_style_are_required_in_version_two() {
    for bad in [
        "{}",
        r#"{"style":"native"}"#,
        r#"{"style":0}"#,
        r#"{"style":null}"#,
    ] {
        let text = EXAMPLE.replace(r#"{"style":"posix"}"#, bad);
        assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    }
    let mut p = sample();
    for (inputs, code) in [
        (vec!["win".into()], "TYPE"),
        (vec![], "ARITY"),
        (vec!["rel_text".into(), "abs_text".into()], "ARITY"),
    ] {
        node(&mut p, "rel").inputs = inputs;
        assert_eq!(
            validate_project(&p).unwrap_err(),
            Diagnostic::new(code, "rel")
        );
    }
    p.graph.nodes.retain(|n| n.id == "rel");
    p.schema_version = 1;
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("VERSION", "rel")
    );
}

#[test]
fn raw_path_constants_and_parameters_cannot_bypass_classification() {
    let text = EXAMPLE.replace(
        r#"{"constant":"../data"}"#,
        r#"{"constant":{"style":"posix","text":"../data","absolute":false}}"#,
    );
    assert_eq!(Project::read(text.as_bytes()).unwrap_err().code, "JSON");
    let mut p = sample();
    node(&mut p, "rel_text").op = Op::Constant(path(Posix, "../data", false));
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "rel_text")
    );
    let mut p = sample();
    let mut param = node(&mut p, "rel_text").clone();
    param.op = Op::Param {
        index: 0,
        ty: Type::Path,
        default: None,
    };
    p.subgraphs.push(Subgraph {
        id: "identity".into(),
        version: 1,
        output: "rel_text".into(),
        exports: vec![],
        stop: None,
        graph: Graph { nodes: vec![param] },
    });
    assert_eq!(
        validate_project(&p).unwrap_err(),
        Diagnostic::new("TYPE", "rel_text")
    );
}

#[test]
fn path_limit_counts_utf8_bytes_instead_of_scalar_values() {
    let mut text = "😀".repeat(4 * 1024 * 1024);
    assert_eq!(Posix.is_absolute(&text), Ok(false));
    text.push('x');
    assert_eq!(Posix.is_absolute(&text), Err("LIMIT"));
}

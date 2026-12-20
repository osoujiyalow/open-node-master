//! cargo run -p onm-sdk --example gain -- --allow-pure
use onm_core::{Graph, Project, Value};
use onm_sdk::{Package, Registry};

fn main() -> Result<(), onm_core::Diagnostic> {
    let pkg = Package::read(include_bytes!("../../../examples/plugins/gain.onmp"))?;
    println!("{} @{} {:?}", pkg.id, pkg.version, pkg.signature()?);
    if std::env::args().skip(1).ne(["--allow-pure"]) {
        return Ok(());
    }
    let mut catalog = Registry::default();
    catalog.register(pkg, true)?;
    catalog.enable("demo", "lab.gain", 1, true)?;
    let base = Project {
        schema_version: 2,
        graph: Graph { nodes: vec![] },
        subgraphs: vec![],
        layout: Default::default(),
    };
    let project = catalog.instantiate("demo", "lab.gain", 1, &base, &[Value::Number(20.)])?;
    let report = onm_engine::run_project(&project, 1)?;
    assert_eq!(report.outputs["result"], Value::Number(42.));
    println!("{:?}", report.outputs);
    Ok(())
}

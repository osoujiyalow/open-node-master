//! A committed state change wakes a subscriber. A read alone does not.
use onm_core::{Diagnostic, Project, Type, Value};
use onm_engine::{
    events::{EventBus, WaitOutcome},
    state::StateSession,
};

fn main() -> Result<(), Diagnostic> {
    let project = Project::read(include_bytes!("../../../examples/state/accumulator.onm"))?;
    let graph = project.subgraphs[0].key();
    let mut session = StateSession::new(&project.subgraphs, 1)?;
    let mut events = EventBus::default();
    events.define("合計", Type::Number)?;
    let id = events.subscribe("合計", "display")?;
    session.define(&graph, "合計", Value::Number(0.), 0)?;

    let update = events.wait(&[id], Some(100))?;
    let previous = session.invoke(&graph, "合計", "read", &[])?;
    assert_eq!(update.take(), None);
    let next = session.invoke(&graph, "合計", "apply", &[Value::Number(42.)])?;
    events.change(
        "合計",
        (*previous.value).clone(),
        (*next.value).clone(),
        |_, _| {},
    )?;
    let Some(WaitOutcome::Event(delivery)) = update.take() else {
        panic!("expected the committed update")
    };
    assert_eq!(*delivery.value, Value::Number(42.));
    println!(
        "{} → {} = {:?}",
        delivery.source, delivery.target, delivery.value
    );
    let idle = events.wait(&[id], Some(100))?;
    events.advance_to(100)?;
    assert_eq!(idle.take(), Some(WaitOutcome::Timeout));
    events.advance_to(101)?;
    assert_eq!(idle.take(), None);
    assert_eq!(update.take(), None);
    println!("Timeout × 1");
    Ok(())
}

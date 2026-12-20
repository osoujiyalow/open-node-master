#![forbid(unsafe_code)]
use dioxus::prelude::*;
use onm_core::graph::{Edge, Graph, Kind, Link};

const PAGE: &str = include_str!("../index.html");
type Snapshot = (Vec<(u32, String)>, Vec<(u32, u32, u32, u8)>);

fn validate((nodes, edges): Snapshot) -> Option<usize> {
    let mut graph = Graph::default();
    for (id, key) in nodes {
        let kind = match key.as_str() {
            "wave" => Kind::Wave,
            "number" => Kind::Number,
            "multiply" => Kind::Multiply,
            "add" => Kind::Add,
            "greater" => Kind::Greater,
            "scope" => Kind::Scope,
            "lamp" => Kind::Lamp,
            _ => return None,
        };
        graph.add(id, kind).ok()?;
    }
    for (id, from, to, port) in edges {
        graph
            .connect(
                id,
                Edge {
                    from,
                    to,
                    link: Link::Data(port),
                },
            )
            .ok()?;
    }
    Some(graph.layers().ok()?.len())
}
fn main() {
    dioxus::launch(app);
}
fn app() -> Element {
    // Only bundled markup is mounted. No user-supplied scripts are evaluated.
    let (markup, script) = PAGE
        .split_once("<body>")
        .unwrap()
        .1
        .split_once("<script>")
        .unwrap();
    let js = script.split_once("</script>").unwrap().0;
    use_effect(move || {
        spawn(async move {
            let source = [
                "window.validateGraph = data => dioxus.send(data);",
                js,
                "while (true) { document.getElementById('native').textContent = await dioxus.recv(); }",
            ].join("\n");
            let mut bridge = document::eval(&source);
            while let Ok(data) = bridge.recv::<Snapshot>().await {
                let status = validate(data)
                    .map_or_else(|| "配線エラー".to_string(), |n| format!("依存関係 {n} 段"));
                if bridge.send(status).is_err() {
                    break;
                }
            }
        });
    });
    rsx! {
        document::Title { "Open Node Master" }
        div { dangerous_inner_html: markup }
    }
}

//! MCP 2025-11-25 over newline-delimited JSON-RPC. Only the worker owns the
//! backend. The reader remains available for pings and cancellation.
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{self, BufRead, Read, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
};

const VERSION: &str = "2025-11-25";
const MAX_FRAME: usize = 8 * 1024 * 1024;
const QUEUE: usize = 8;

pub trait Backend {
    fn tools(&mut self) -> Vec<Value>;
    fn call(&mut self, name: &str, args: Value) -> Result<Value, Value>;
    fn set_cancel(&mut self, _cancel: Arc<AtomicBool>) {}
}

#[derive(Default, PartialEq)]
enum State {
    #[default]
    New,
    Negotiated,
    Ready,
}

struct Work {
    id: Value,
    call: Option<(String, Value)>,
    cancel: Arc<AtomicBool>,
}

type Pending = Mutex<HashMap<String, Arc<AtomicBool>>>;

fn valid_id(id: &Value) -> bool {
    id.is_string() || id.is_i64() || id.is_u64()
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn ok(id: &Value, result: Value) -> Value {
    let mut reply = json!({"jsonrpc":"2.0","id":id});
    reply["result"] = result;
    reply
}

fn send(out: &Mutex<impl Write>, reply: Value) -> io::Result<()> {
    let mut line = serde_json::to_vec(&reply)?;
    if line.len() > MAX_FRAME {
        line = serde_json::to_vec(&error(&reply["id"], -32603, "Response exceeds frame limit"))?;
        if line.len() > MAX_FRAME {
            line =
                serde_json::to_vec(&error(&Value::Null, -32603, "Response exceeds frame limit"))?;
        }
    }
    line.push(b'\n');
    let mut stream = out.lock().unwrap();
    stream.write_all(&line)?;
    stream.flush()
}

fn result_of(call: Result<Value, Value>) -> Value {
    let (value, failed) = match call {
        Ok(value) => (value, false),
        Err(value) => (value, true),
    };
    let mut result = json!({"content":[{"type":"text","text":value.to_string()}],"isError":failed});
    if !failed {
        result["structuredContent"] = if value.is_object() {
            value
        } else {
            json!({"value":value})
        };
    }
    result
}

fn worker(
    mut backend: impl Backend,
    queue: mpsc::Receiver<Work>,
    pending: &Pending,
    out: &Mutex<impl Write>,
) -> io::Result<()> {
    for work in queue {
        let key = work.id.to_string();
        if work.cancel.load(Ordering::Relaxed) {
            pending.lock().unwrap().remove(&key);
            continue;
        }
        backend.set_cancel(work.cancel.clone());
        let result = match work.call {
            Some((name, args)) => result_of(backend.call(&name, args)),
            None => json!({"tools":backend.tools()}),
        };
        pending.lock().unwrap().remove(&key);
        if !work.cancel.load(Ordering::Relaxed) {
            send(out, ok(&work.id, result))?;
        }
    }
    Ok(())
}

impl State {
    fn dispatch(
        &mut self,
        mut msg: Value,
        pending: &Pending,
        queue: &SyncSender<Work>,
    ) -> Option<Value> {
        let Some(method) = msg["method"].as_str() else {
            // No server-initiated requests. Never answer a client response.
            if msg["jsonrpc"] == "2.0"
                && (msg.get("result").is_some() || msg.get("error").is_some())
            {
                return None;
            }
            return Some(error(&Value::Null, -32600, "Invalid request"));
        };
        if msg["jsonrpc"] != "2.0" || msg.get("id").is_some_and(|id| !valid_id(id)) {
            return Some(error(&Value::Null, -32600, "Invalid request"));
        }
        let params_valid = msg.get("params").is_none_or(Value::is_object);
        let Some(id) = msg.get("id") else {
            if params_valid {
                match method {
                    "notifications/initialized" if *self == State::Negotiated => {
                        *self = State::Ready
                    }
                    "notifications/cancelled" => {
                        let target = &msg["params"]["requestId"];
                        if let Some(flag) = pending.lock().unwrap().get(&target.to_string()) {
                            flag.store(true, Ordering::Relaxed);
                        }
                    }
                    _ => {}
                }
            }
            return None;
        };
        let invalid = || Some(error(id, -32602, "Invalid params"));
        if !params_valid {
            return invalid();
        }
        let key = id.to_string();
        if pending.lock().unwrap().contains_key(&key) {
            return Some(error(id, -32600, "Request ID already pending"));
        }
        let params = &msg["params"];
        match method {
            "ping" => return Some(ok(id, json!({}))),
            "initialize" if *self == State::New => {
                if !params["protocolVersion"].is_string()
                    || !params["capabilities"].is_object()
                    || !params["clientInfo"]["name"].is_string()
                    || !params["clientInfo"]["version"].is_string()
                {
                    return invalid();
                }
                *self = State::Negotiated;
                return Some(ok(
                    id,
                    json!({
                        "protocolVersion":VERSION,
                        "capabilities":{"tools":{"listChanged":false}},
                        "serverInfo":{"name":"onm-mcp","version":env!("CARGO_PKG_VERSION")}
                    }),
                ));
            }
            "initialize" => return Some(error(id, -32600, "Already initialized")),
            _ if *self != State::Ready => return Some(error(id, -32002, "Server not initialized")),
            "tools/list" if params.get("cursor").is_some() => return invalid(),
            "tools/list" => {}
            "tools/call" => {
                if !params["name"].is_string()
                    || params.get("arguments").is_some_and(|a| !a.is_object())
                    || params.get("task").is_some()
                {
                    return invalid();
                }
            }
            _ => return Some(error(id, -32601, "Method not found")),
        }
        let id = id.clone();
        let call = (method == "tools/call").then(|| {
            let name = msg["params"]["name"].as_str().unwrap().to_owned();
            let args = msg["params"]
                .as_object_mut()
                .unwrap()
                .remove("arguments")
                .unwrap_or_else(|| json!({}));
            (name, args)
        });
        let cancel = Arc::new(AtomicBool::new(false));
        pending.lock().unwrap().insert(key.clone(), cancel.clone());
        if queue
            .try_send(Work {
                id: id.clone(),
                call,
                cancel,
            })
            .is_err()
        {
            pending.lock().unwrap().remove(&key);
            return Some(error(&id, -32000, "Server busy"));
        }
        None
    }
}

fn run(
    mut input: impl BufRead,
    output: impl Write + Send,
    backend: impl Backend + Send,
) -> io::Result<()> {
    let out = Mutex::new(output);
    let pending = Pending::default();
    std::thread::scope(|scope| {
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let worker = scope.spawn(|| worker(backend, rx, &pending, &out));
        let mut state = State::New;
        let mut line = Vec::new();
        loop {
            line.clear();
            let size = input
                .by_ref()
                .take((MAX_FRAME + 1) as u64)
                .read_until(b'\n', &mut line)?;
            if size == 0 {
                break;
            }
            if line.last() != Some(&b'\n') {
                if size > MAX_FRAME {
                    input.skip_until(b'\n')?;
                    send(&out, error(&Value::Null, -32600, "Frame too large"))?;
                    continue;
                }
                send(&out, error(&Value::Null, -32700, "Incomplete frame"))?;
                break;
            }
            let reply = match onm_core::parse_unique_json(&line) {
                Ok(msg) => state.dispatch(msg, &pending, &tx),
                Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
            };
            if let Some(reply) = reply {
                send(&out, reply)?;
            }
        }
        drop(tx);
        worker
            .join()
            .map_err(|_| io::Error::other("MCP worker failed"))?
    })
}

pub fn serve(backend: impl Backend + Send + 'static) {
    if let Err(e) = run(io::stdin().lock(), io::stdout(), backend) {
        eprintln!("MCP stdio: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;
    impl Backend for Echo {
        fn tools(&mut self) -> Vec<Value> {
            vec![json!({"name":"echo","inputSchema":{"type":"object"}})]
        }
        fn call(&mut self, name: &str, args: Value) -> Result<Value, Value> {
            if name == "echo" {
                Ok(args)
            } else {
                Err(json!({"code":"DENIED"}))
            }
        }
    }

    fn exchange(input: &str) -> Vec<Value> {
        let mut out = Vec::new();
        run(input.as_bytes(), &mut out, Echo).unwrap();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[test]
    fn negotiation_queues_calls_only_after_initialized() {
        let responses = exchange(
            r#"{"jsonrpc":"2.0","id":0,"method":"ping"}
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","clientInfo":{"name":"test","version":"1"},"capabilities":{}}}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":3,"method":"tools/list"}
{"jsonrpc":"2.0","id":"four","method":"tools/call","params":{"name":"echo","arguments":{"name":"温度\n計測"}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"other"}}
"#,
        );
        assert_eq!(responses.len(), 6);
        assert_eq!(responses[0]["result"], json!({}));
        assert_eq!(responses[1]["result"]["protocolVersion"], VERSION);
        assert_eq!(responses[2]["error"]["code"], -32002);
        assert_eq!(responses[3]["result"]["tools"][0]["name"], "echo");
        assert_eq!(responses[4]["id"], "four");
        let result = &responses[4]["result"];
        assert_eq!(result["structuredContent"]["name"], "温度\n計測");
        assert_eq!(
            result["content"][0]["text"],
            result["structuredContent"].to_string()
        );
        assert_eq!(responses[5]["result"]["isError"], true);
    }

    #[test]
    fn cancellation_matches_id_type_and_suppresses_reply() {
        let mut state = State::Ready;
        let (tx, rx) = mpsc::sync_channel(1);
        let pending = Pending::default();
        assert!(
            state
                .dispatch(
                    json!({"jsonrpc":"2.0","method":"tools/call","id":42,"params":{"name":"echo"}}),
                    &pending,
                    &tx
                )
                .is_none()
        );
        for id in [json!("42"), json!(42)] {
            let msg = json!({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":id}});
            assert!(state.dispatch(msg, &pending, &tx).is_none());
            assert_eq!(
                pending.lock().unwrap()["42"].load(Ordering::Relaxed),
                id == 42
            );
        }
        drop(tx);
        let output = Mutex::new(Vec::new());
        worker(Echo, rx, &pending, &output).unwrap();
        assert!(output.into_inner().unwrap().is_empty());
        assert!(pending.into_inner().unwrap().is_empty());
    }

    #[test]
    fn oversized_and_invalid_lines_do_not_consume_next_frame() {
        let responses = exchange(&format!(
            "{}\n{{\n[]\n{{\"jsonrpc\":\"2.0\",\"id\":8,\"method\":\"ping\"}}\n",
            " ".repeat(MAX_FRAME + 1)
        ));
        assert_eq!(responses[0]["error"]["code"], -32600);
        assert_eq!(responses[1]["error"]["code"], -32700);
        assert_eq!(responses[2]["error"]["code"], -32600);
        assert_eq!(responses[3]["id"], 8);
    }
}

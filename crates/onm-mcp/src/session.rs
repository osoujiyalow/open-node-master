use crate::{
    LIMIT,
    patch::{changes_schema, patch},
    protocol::Backend,
};
use onm_core::{Diagnostic, Graph, GraphRef, Project, i18n::Lang, validate_project};
use serde_json::{Value, json};
use std::{
    fs::File,
    io::Write,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub struct Session {
    pub project: Project,
    pub revision: u64,
    pub lang: Lang,
    pub read: bool,
    pub edit: bool,
    pub run: bool,
    pub output: Option<PathBuf>,
    pub deadline: Instant,
    pub cancel: Arc<AtomicBool>,
}

const TOOLS: [(&str, &str, &str); 6] = [
    (
        "onm_inspect",
        "配線とノードを取得。定数とケースの値は非公開。",
        "Inspect IDs, labels and wiring. Constant and case values are hidden.",
    ),
    (
        "onm_validate",
        "実行せずに型と配線を検証。",
        "Validate types and wiring without executing.",
    ),
    (
        "onm_preview",
        "変更案を検証。適用しません。",
        "Check a batch without applying. Omit scope for the main graph.",
    ),
    (
        "onm_apply",
        "変更を一括適用。実行許可は失効。",
        "Apply one batch in memory. Invalidates run permission. Omit scope for main.",
    ),
    (
        "onm_save",
        "指定済みの新規ファイルに保存。",
        "Save a copy to the preapproved new file once.",
    ),
    (
        "onm_run",
        "起動時の版を実行し表示値を返す。",
        "Run only the initial revision and return display values.",
    ),
];

fn descriptor(name: &str, description: &str) -> Value {
    let rev = json!({"type":"integer","minimum":0});
    let mut fields = json!({});
    let mut required = vec![];
    if !matches!(name, "onm_inspect" | "onm_validate") {
        fields["revision"] = rev.clone();
        required.push("revision");
    }
    let mut result = json!({"revision":rev});
    match name {
        "onm_preview" | "onm_apply" => {
            fields["scope"] = json!({"type":"object","required":["id","version"],"additionalProperties":false,
 "properties":{"id":{"type":"string"},"version":{"type":"integer","minimum":1}}});
            fields["changes"] = changes_schema();
            required.push("changes");
            result["changes"] = json!({"type":"integer"});
            result["applied"] = json!({"type":"boolean"});
        }
        "onm_run" => result["outputs"] = json!({"type":"object"}),
        "onm_inspect" => {
            result["graph"] = json!({"type":"object"});
            result["subgraphs"] = json!({"type":"array","items":{"type":"object"}});
        }
        "onm_validate" => result["valid"] = json!({"type":"boolean"}),
        _ => result["saved"] = json!({"type":"boolean"}),
    }
    let keys = result.as_object().unwrap().keys().collect::<Vec<_>>();
    json!({"name":name,"description":description,
 "inputSchema":{"type":"object","properties":fields,"required":required,"additionalProperties":false},
 "outputSchema":{"type":"object","properties":result,"required":keys,"additionalProperties":false}})
}

fn view(graph: &Graph) -> Value {
    let nodes = graph
        .nodes
        .iter()
        .map(|n| {
            let mut op = json!(n.op);
            if let Some(object) = op.as_object_mut() {
                for (key, payload) in object {
                    match key.as_str() {
                        "constant" | "case" => *payload = Value::Null,
                        "param" => {
                            if let Some(p) = payload.as_object_mut() {
                                p.remove("default");
                            }
                        }
                        _ => (),
                    }
                }
            }
            json!({"id":n.id,"label":n.label,"inputs":n.inputs,"after":n.after,"op":op})
        })
        .collect::<Vec<_>>();
    json!({"nodes":nodes})
}

fn err(code: &'static str) -> Diagnostic {
    Diagnostic::new(code, "")
}
impl Session {
    fn active(&self) -> Result<(), Diagnostic> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(err("CANCELLED"));
        }
        if Instant::now() >= self.deadline {
            return Err(err("EXPIRED"));
        }
        Ok(())
    }
    fn allowed(&self, name: &str) -> bool {
        match name {
            "onm_inspect" | "onm_validate" => self.read,
            "onm_preview" | "onm_apply" => self.edit,
            "onm_run" => self.run && self.revision == 0,
            "onm_save" => self.edit && self.output.is_some(),
            _ => false,
        }
    }
    fn execute(&mut self, name: &str, args: Value) -> Result<Value, Diagnostic> {
        self.active()?;
        if !self.allowed(name) {
            return Err(err("DENIED"));
        }
        let fields = args.as_object().ok_or(err("ARGUMENT"))?;
        let expected: &[&str] = match name {
            "onm_inspect" | "onm_validate" => &[],
            "onm_apply" | "onm_preview" => &["revision", "changes", "scope"],
            _ => &["revision"],
        };
        if fields.keys().any(|s| !expected.contains(&s.as_str())) {
            return Err(err("ARGUMENT"));
        }
        if !expected.is_empty()
            && args["revision"].as_u64().ok_or(err("ARGUMENT"))? != self.revision
        {
            return Err(err("CONFLICT"));
        }
        let revision = self.revision;
        let data = match name {
            "onm_inspect" => {
                let bodies=self.project.subgraphs.iter().map(|d|json!({"id":d.id,"version":d.version,"output":d.output,"exports":d.exports,"stop":d.stop,"graph":view(&d.graph)})).collect::<Vec<_>>();
                json!({"revision":revision,"graph":view(&self.project.graph),"subgraphs":bodies})
            }
            "onm_validate" => {
                validate_project(&self.project)?;
                json!({"revision":revision,"valid":true})
            }
            "onm_preview" | "onm_apply" => {
                let scope = if let Some(value) = fields.get("scope") {
                    if !value.is_object() || value["version"].as_u64().unwrap_or_default() == 0 {
                        return Err(err("ARGUMENT"));
                    }
                    Some(
                        serde_json::from_value::<GraphRef>(value.clone())
                            .map_err(|_| err("ARGUMENT"))?,
                    )
                } else {
                    None
                };
                let changes = &args["changes"];
                let next = patch(&self.project, scope.as_ref(), changes)?;
                if next.to_v2_bytes()?.len() > LIMIT {
                    return Err(err("LIMIT"));
                }
                let apply = name == "onm_apply";
                self.active()?;
                if apply {
                    self.project = next;
                    self.revision += 1;
                }
                return Ok(
                    json!({"revision":self.revision,"applied":apply,"changes":changes.as_array().unwrap().len()}),
                );
            }
            "onm_run" => {
                let report = onm_engine::debug_project(&self.project, &mut |_| self.active())?;
                json!({"revision":revision,"outputs":report.outputs})
            }
            "onm_save" => {
                validate_project(&self.project)?;
                let bytes = self.project.to_v2_bytes()?;
                if bytes.len() > LIMIT {
                    return Err(err("LIMIT"));
                }
                self.active()?;
                let path = self.output.as_ref().ok_or(err("DENIED"))?;
                let mut file = File::create_new(path).map_err(|_| err("SAVE"))?;
                file.write_all(&bytes)
                    .and_then(|_| file.sync_all())
                    .map_err(|_| err("SAVE"))?;
                self.output = None;
                return Ok(json!({"revision":revision,"saved":true}));
            }
            _ => return Err(err("DENIED")),
        };
        if serde_json::to_vec(&data).map_err(|_| err("LIMIT"))?.len() > LIMIT {
            return Err(err("LIMIT"));
        }
        self.active()?;
        Ok(data)
    }
}
impl Backend for Session {
    fn set_cancel(&mut self, cancel: Arc<AtomicBool>) {
        self.cancel = cancel;
    }
    fn tools(&mut self) -> Vec<Value> {
        if Instant::now() >= self.deadline {
            return vec![];
        }
        TOOLS
            .iter()
            .filter(|(name, ..)| self.allowed(name))
            .map(|(name, ja, en)| descriptor(name, if self.lang == Lang::Ja { ja } else { en }))
            .collect()
    }
    fn call(&mut self, name: &str, args: Value) -> Result<Value, Value> {
        let result = self.execute(name, args);
        let action = TOOLS
            .iter()
            .find(|t| t.0 == name)
            .map_or("unknown", |t| t.0);
        let status = result.as_ref().err().map_or("OK", |e| e.code);
        eprintln!(
            "{}",
            json!({"tool":action,"revision":self.revision,"status":status})
        );
        result.map_err(|d| {
            let mut error =
                json!({"code":d.code,"message":self.lang.message(d.code),"revision":self.revision});
            if self.read && !d.node.is_empty() && self.active().is_ok() {
                error["node"] = json!(d.node)
            }
            error
        })
    }
}

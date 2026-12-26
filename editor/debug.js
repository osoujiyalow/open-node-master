// Debug data belongs to the open document only. Never persist values in
// the project, recovery snapshots or libraries.
const dbg = {
  open: false, calls: [], callEvents: [], callsTruncated: false,
  transfers: [], transfersTruncated: false, transferRun: null,
  transferCounts: new Map(),
  identity: null,
  history: [], historyBytes: 0,
  breaks: new Map(),
  probes: new Map(),
  state: "idle",
  values: new Map(),
  edges: new Set(),
  at: null,
  error: "",
  worker: null,
};
function debugGraph() {
  return scope ? ref(current()) : null;
}
function debugKey(graph, id) {
  return str([graph?.id, graph?.version, id]);
}
function debugValue(value) {
  if (isSetValue(value)) return brief(value);
  if (value?.kind === "set" && Array.isArray(value.preview))
    return setPreview(value.dtype, value.preview, value.length);
  if (Array.isArray(value?.bytes)) return brief(value);
  if (["tensor", "vector"].includes(value?.kind) && value.dtype === "u8" && Array.isArray(value.preview))
    return (value.kind === "tensor" ? "Tensor<u8,1> " : "Vector<u8> ") + bytesPreview(value.preview, value.length);
  if (["tensor", "vector"].includes(value?.kind) && Array.isArray(value.preview)) {
    const type = value.kind === "tensor" ? "Tensor<" + value.dtype + ",1>" : "Vector<" + value.dtype + ">";
    const entries = value.length > 64
      ? [...value.preview.slice(0, 32), "…", ...value.preview.slice(-32)] : value.preview;
    return type + " [" + entries.join(", ") + "] × " + value.length;
  }
  if (value?.kind === "bytes" && Array.isArray(value.preview))
    return bytesPreview(value.preview, value.length);
  if (isBitSetValue(value) || isPathValue(value)) return brief(value);
  if (value?.kind === "path" && typeof value.preview === "string")
    return brief({ ...value, text: value.preview }) + " … (" + value.length + ")";
  if (value?.kind === "bit_set" && typeof value.preview === "string")
    return value.preview + " (" + value.length + t(" ビット)", " bits)");
  if (value && Object.hasOwn(value, "preview"))
    return str(value.preview) + " … (" + value.length + ")";
  return str(value);
}
function debugNode(graph, id) {
  return (graph ? lookup(graph) : project)?.graph.nodes.find(
    (n) => n.id === id,
  );
}
function debugLocate(graph, id) {
  const target = debugNode(graph, id);
  if (!target || composing) return;
  treeOpen(graph ? defs().indexOf(lookup(graph)) + 1 : 0, target);
}
function debugToggle(kind, graph, id) {
  if (composing || !debugNode(graph, id) || (splitView() && !focusDebugDiagram())) return;
  const key = debugKey(graph, id);
  const map = kind === "probe" ? dbg.probes : dbg.breaks;
  if (!map.delete(key)) map.set(key, { graph, id });
  if (kind === "breakpoint") dbg.worker?.postMessage({ breaks: debugBreaks() });
  $("watch").dataset.tab = kind === "probe" ? "probes" : "breakpoints";
  const opening = !dbg.open;
  dbg.open = true;
  renderDebug();
  if (opening) fit();
}
function renderDebug() {
  renderDebugBar();
  $("watch").hidden = !dbg.open;
  $("report").hidden = dbg.open;
  $("trace").hidden = dbg.open;
  $("results").textContent = dbg.open
    ? t("デバッグ", "Debug")
    : t("実行結果", "Results");
  for (const id of ["run", "front", "check", "save", "open", "example"])
    $(id).disabled = !!dbg.worker;
  if (dbg.open) renderWatch();
  paintDebug();
}
function releaseDebugger() {
  clearTimeout(dbg.timer);
  dbg.worker?.terminate();
  dbg.worker = null;
  syncPanelMirror();
}
function resetDebug(replace = false) {
  $("probeHistory")?.close();
  $("innerDebugMenu")?.close();
  const stopped = !!dbg.worker;
  releaseDebugger();
  if (replace) {
    dbg.identity = null;
    dbg.breaks.clear();
    dbg.probes.clear();
    dbg.open = false;
    $("watch").dataset.tab = "probes";
  }
  dbg.calls = [];
  dbg.transfers = [];
  dbg.transferCounts.clear();
  dbg.history = [];
  dbg.historyBytes = 0;
  dbg.transfersTruncated = false;
  dbg.transferRun = null;
  dbg.callEvents = [];
  dbg.callsTruncated = false;
  dbg.values.clear();
  dbg.edges.clear();
  Object.assign(dbg, {
    state: stopped && !replace ? "stopped" : "idle",
    at: null,
    error: "",
    ns: null,
    memory: null,
    reserved: null,
    ticket: null,
  });
  for (const map of [dbg.breaks, dbg.probes]) {
    for (const [key, { graph, id }] of map)
      if (!debugNode(graph, id)) {
        map.delete(key);
        dbg.error = t(
          "削除されたノードの設定を解除しました。",
          "Removed debug settings for deleted nodes.",
        );
      }
  }
}
function debugError(message) {
  releaseDebugger();
  dbg.state = "error";
  dbg.error = message;
  renderDebug();
}
function debugDeadline() {
  clearTimeout(dbg.timer);
  // Time spent waiting for the user does not consume a run's time limit.
  dbg.timer = setTimeout(
    () => debugError(t("実行時間の上限です", "Run timed out")),
    15000,
  );
}
function trackInputs(ev) {
  const n = debugNode(ev.graph, ev.id);
  for (const source of n?.inputs || [])
    dbg.edges.add(debugKey(ev.graph, [source, ev.id]));
}
function debugMessage(data) {
  acceptProbeHistory(data);
  for (const event of data.transfers || []) {
    dbg.transfers.push(event);
    const key = debugKey(event.graph, [event.source, event.target, event.index]);
    dbg.transferCounts.set(key, (dbg.transferCounts.get(key) || 0) + 1);
  }
  if (data.transfersTruncated) dbg.transfersTruncated = true;
  if (data.callsTruncated) dbg.callsTruncated = true;
  for (const event of data.calls || []) {
    // Keep the original event order separately from the start-ordered table.
    // Only retain the CallEvent fields. Node values and debug data stay out.
    if (event.start) {
      const {id, graph, parent, origin} = event.start;
      const start = {id, graph:graph ? ref(graph) : null, parent, origin};
      dbg.callEvents.push({start});
      dbg.calls.push({...start, status:null});
    } else if (event.end && dbg.calls[event.end.id]) {
      const {id, status} = event.end;
      dbg.callEvents.push({end:{id, status}});
      dbg.calls[id].status = status;
    }
  }
  for (const item of data.values || []) {
    const key = debugKey(item.graph, item.id);
    item.count += dbg.values.get(key)?.count || 0;
    dbg.values.set(key, item);
    trackInputs(item);
  }
  if (data.at) trackInputs(data.at);
  dbg.memory = data.memory;
  dbg.reserved = data.reserved;
  dbg.at = data.at;
  if (data.error) return debugError(data.error);
  if (data.kind === "progress") {
    // Avoid rebuilding tables on each loop iteration.
    if (performance.now() - dbg.lastPaint > 180) {
      renderDebugBar();
      paintDebug();
      renderWatch();
      dbg.lastPaint = performance.now();
    }
    return;
  }
  clearTimeout(dbg.timer);
  if (data.kind === "paused") {
    dbg.error = data.conditionError
      ? t(
          "停止条件の入力が欠落、型違い、または省略されています。",
          "Condition input is missing, incompatible or truncated.",
        )
      : "";
    dbg.ticket = data.ticket;
    dbg.state = "paused";
    syncPanelMirror();
    const { graph, id } = data.at;
    if (!composing && !revealInnerPause(graph, id)) {
      if ($("caseFrame") || debugKey(debugGraph(), id) !== debugKey(graph, id))
        debugLocate(graph, id);
      else {
        const point = viewPositions().get(id);
        const canvas = $("canvas");
        if (
          point &&
          (point.x * scale + dx < 10 ||
            (point.x + viewWidth(node(id))) * scale + dx > canvas.clientWidth - 10 ||
            point.y * scale + dy < 10 ||
            (point.y + viewHeight(node(id))) * scale + dy >
              canvas.clientHeight - 35)
        )
          debugLocate(graph, id);
      }
    }
  } else if (data.kind === "complete") {
    mirrorSessions.set(data.result, dbg.worker.sessionId);
    releaseDebugger();
    dbg.state = "done";
    dbg.at = null;
    result = data.result;
    dbg.ns = result.ns;
    draw();
    report();
  }
  renderDebug();
}
function liveFrames(snapshot = dbg.calls) {
  const frame = dbg.at?.frame;
  if (dbg.state !== "paused" || dbg.callsTruncated || !Number.isSafeInteger(frame)) return [];
  const path = [];
  let id = frame;
  while (id >= 0) {
    const entry = snapshot[id];
    if (!entry || entry.id !== id || entry.status !== null) return [];
    path.push(entry);
    if (id === 0) return entry.parent === null && entry.graph === null ? path : [];
    if (!entry.graph || !Number.isSafeInteger(entry.parent) || entry.parent >= id) return [];
    id = entry.parent;
  }
  return [];
}

function debugCommand(command, frame) {
  if (composing || !dbg.open) return;
  if (command === "stop") {
    releaseDebugger();
    dbg.state = "stopped";
    dbg.at = null;
    renderDebug();
    return;
  }
  if (command === "pause") {
    if (dbg.state === "running") dbg.worker.postMessage({ command });
    return;
  }
  if (command === "start") {
    if (job || dbg.worker) return;
    resetDebug();
    trace = false;
    result = null;
    wire = null;
    const worker = (dbg.worker = new Worker(workerUrl));
    worker.sessionId = "D" + (++mirrorSequence);
    dbg.transferRun = worker.sessionId;
    worker.onmessage = ({ data }) => {
      if (worker === dbg.worker) debugMessage(data);
    };
    worker.onerror = (e) => {
      if (worker === dbg.worker) debugError(e.message);
    };
    dbg.state = "running";
    dbg.lastPaint = performance.now();
    $("watch").dataset.tab = "probes";
    draw();
    report();
    worker.postMessage({
      debug: { breaks: debugBreaks() },
      input: new TextEncoder().encode(str(project) + "\n").buffer,
      lang: t("ja", "en"),
    });
  } else {
    if (
      dbg.state !== "paused" ||
      !["into", "over", "out", "continue", "outFrame"].includes(command) ||
      (command === "outFrame" && !liveFrames().some(row => row.id === frame))
    )
      return;
    dbg.state = "running";
    syncPanelMirror();
    dbg.error = "";
    dbg.worker.postMessage({
      command, frame,
      ticket: dbg.ticket,
      breaks: debugBreaks(),
    });
  }
  debugDeadline();
  renderDebug();
}

// A condition is one typed scalar comparison. No scripting or implicit casts.
function parseDebugCondition(text) {
  const match = /^(\d+)\s*(==|!=|<=|>=|<|>)\s*(.+)$/.exec(text);
  if (!match) throw Error();
  const index = Number(match[1]),
    operator = match[2],
    value = JSON.parse(match[3]);
  if (
    index >= 64 ||
    !["string", "boolean", "number"].includes(typeof value) ||
    (typeof value === "number"
      ? !Number.isFinite(value)
      : !["==", "!="].includes(operator))
  )
    throw Error();
  return { text, index, operator, value };
}
function debugCondition(entry) {
  const current = entry.condition;
  const answer = prompt(
    t(
      '入力 1 は条件式の番号 0、入力 2 は番号 1 です。\n例  0 >= 3  または  0 == "測定開始"\n空欄で毎回停止',
      'Use zero-based indices. In 1 is index 0 and In 2 is index 1.\nFor example, 0 >= 3 or 0 == "Start"\nLeave empty to stop every time',
    ),
    current?.text || "",
  );
  if (answer === null) return;
  try {
    const text = answer.trim();
    if (!text) delete entry.condition;
    else entry.condition = parseDebugCondition(text);
    dbg.error = "";
    dbg.worker?.postMessage({ breaks: debugBreaks() });
  } catch {
    dbg.error = t(
      "入力番号 0～63 と比較演算子、JSON の数値・文字列・真偽値を指定してください。",
      "Use input 0–63, a comparison and a JSON number, string or boolean.",
    );
  }
  renderWatch();
}
function debugBreaks() {
  return [...dbg.breaks].map(([key, entry]) => [key, entry.condition || null]);
}

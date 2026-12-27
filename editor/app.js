"use strict";
const $ = (id) => document.getElementById(id),
  clone = structuredClone;
// ONM numbers are plain JSON values. Preserve IEEE negative zero even in
// browsers where JSON.stringify would otherwise turn it into positive zero.
function str(value, _unused, space) {
  let fallback = false;
  const json = JSON.stringify(value, (_, v) => {
    if (!Object.is(v, -0)) return v;
    if (typeof JSON.rawJSON === "function") return JSON.rawJSON("-0.0");
    fallback = true;
    return v;
  }, space);
  if (!fallback) return json;
  // Pick a quoted token absent from all keys and values, including user text.
  const used = new Set(json.match(/"~onm\d+~"/g));
  let i = 0;
  while (used.has('"~onm' + i + '~"')) i++;
  const token = "~onm" + i + "~";
  return JSON.stringify(value, (_, v) => Object.is(v, -0) ? token : v, space)
    .replaceAll(JSON.stringify(token), "-0.0");
}
let en = false,
  project,
  name,
  scope = 0,
  selected = new Set(),
  wire,
  drag,
  scale,
  dx,
  dy,
  undo = [],
  redo = [],
  result,
  trace = false,
  job,
  composing = false,
  dirty = false;
const t = (ja, english) => (en ? english : ja);
const defs = () => project.subgraphs,
  current = () => defs()[scope - 1] || project,
  nodes = () => current().graph.nodes;
const node = (id) => nodes().find((n) => n.id === id),
  op = (n) => (typeof n.op === "string" ? n.op : Object.keys(n.op)[0]);
const ref = (d) => ({ id: d.id, version: d.version }),
  same = (d, r) => d.id === r?.id && d.version === r.version;
const lookup = (r) => defs().find((d) => same(d, r));
const items = new Map(
  catalog
    .trim()
    .split("\n")
    .map((line) => {
      const [code, id, title, sig] = line.split("\t"),
        [ja, eng] = title.split(" / ");
      return [id, { ja: ja.split("（")[0], eng, sig, line }];
    }),
);

const isBranch = k => k === "branch" || k === "text_branch";
function branchTargets(operation) {
  if (operation.branch) return [operation.branch.when_true, operation.branch.when_false];
  const text = operation.text_branch;
  return text ? [...Object.values(text.arms), text.default] : [];
}

// Preserve repeated references. Editing a loop body used twice is unsafe.
function graphTargets(operation) {
  const sequence = operation.sequence;
  return [operation.call, operation.for_loop?.body, operation.while_loop?.body,
    ...(sequence?.steps || []), sequence?.cleanup, ...branchTargets(operation)].filter(Boolean);
}

function branchDefinitions(operation) {
  const index = new Map();
  for (const d of defs()) {
    const key = libraryKey(d);
    index.set(key, index.has(key) ? undefined : d);
  }
  return new Set(branchTargets(operation).map(r => index.get(libraryKey(r))));
}

function uniqueBranchTarget(r) {
  const matches = defs().filter(d => same(d, r));
  return matches.length === 1 ? matches[0] : undefined;
}

function branchPanel(panel, n) {
  const operation = n.op, text = operation.text_branch;
  const keys = text ? Object.keys(text.arms) : [];
  const pageSize = 20;
  let matches = keys, page = 0, query = "";
  let search, prev, next, status;
  button(panel, t("分岐表を編集", "Edit branches"), () => editBranch(n)).id = "editBranch";
  if (keys.length > pageSize) {
    search = el(panel, "input");
    search.id = "branchSearch";
    search.type = "search";
    search.autocomplete = "off";
    search.placeholder = t("キーまたは分岐先 ID で検索", "Search by key or target ID");
    search.setAttribute("aria-label", search.placeholder);
    const pager = el(panel, "div");
    pager.id = "branchPickPager";
    prev = button(pager, t("前へ", "Previous"), () => navigate(page - 1));
    prev.id = "branchPickPrev";
    status = el(pager, "span");
    status.id = "branchPickPage";
    status.setAttribute("aria-live", "polite");
    next = button(pager, t("次へ", "Next"), () => navigate(page + 1));
    next.id = "branchPickNext";
    search.oninput = e => { if (!e.isComposing) filter(); };
    search.addEventListener("compositionend", () => queueMicrotask(filter));
  }
  const pick = el(panel, "select");
  pick.id = "branchTarget";
  pick.setAttribute("aria-label", t("分岐先", "Branch target"));
  pick.style.width = "100%";
  // Keep each rendered option paired with the exact reference it displayed.
  // A filtered index is not an index into the original branch table.
  const choices = new WeakMap();
  function selectedDefinition() {
    if (!pick.isConnected || node(n.id) !== n || n.op !== operation ||
        (search && search.value !== query)) return;
    const choice = choices.get(pick.selectedOptions[0]);
    if (!choice || !same(choice.shown, choice.read())) return;
    return uniqueBranchTarget(choice.shown);
  }
  const open = button(panel, t("↗ 分岐先を開く", "↗ Open target"), () => {
    if (composing) return;
    const d = selectedDefinition();
    if (d) go(defs().indexOf(d) + 1);
  });
  open.id = "openBranchTarget";
  pick.onchange = () => { open.disabled = !selectedDefinition(); };

  function filter() {
    if (composing || !search.isConnected || query === search.value) return;
    query = search.value;
    matches = query ? keys.filter(key =>
      key.includes(query) || text.arms[key].id.includes(query)) : keys;
    navigate(0);
  }
  function navigate(index) {
    if (composing || !search.isConnected || search.value !== query) return;
    page = index;
    show();
  }
  function show() {
    pick.replaceChildren();
    function add(label, read) {
      const shown = ref(read());
      const option = new Option(label + " → " + shown.id + " @" + shown.version, String(pick.length));
      choices.set(option, {shown, read});
      pick.add(option);
    }
    if (text) {
      const start = page * pageSize;
      for (const key of matches.slice(start, start + pageSize))
        add(str(key), () => operation.text_branch?.arms?.[key]);
      add(t("既定", "Default"), () => operation.text_branch?.default);
    } else {
      add(t("真", "True"), () => operation.branch?.when_true);
      add(t("偽", "False"), () => operation.branch?.when_false);
    }
    if (search) {
      const pages = Math.max(1, Math.ceil(matches.length / pageSize));
      prev.disabled = page === 0;
      next.disabled = page + 1 >= pages;
      status.textContent = (page + 1) + " / " + pages + " · " + matches.length + t("件", " keys");
    }
    pick.onchange();
  }
  show();
}

const realFunctions = new Set(["power", "sqrt", "log", "exp", "sin", "cos", "tan", "inverse_trig", "round_even", "ceil", "floor"]);
const comparisonOps = new Set(["equal", "not_equal", "greater", "less", "greater_equal", "less_equal"]);
const booleanOps = new Set(["bool_and", "bool_or", "bool_xor", "bool_not"]);
const bitwiseOps = new Set(["bit_and", "bit_xor", "bit_not", "bit_shift", "bit_rotate", "bit_extract"]);
const hasBitDirection = k => k === "bit_shift" || k === "bit_rotate";
const groups = [
  ["計測", "Acquisition", "#057a89", "acquire", "∿"],
  ["同期", "Synchronization", "#0c7363", "pipeline stream_tap", "⇶ ◫"],
  ["時間制御", "Timing", "#98510e", "periodic timing_tap timestamp split_timestamp", "◷ Δ UTC s"],
  ["基本", "Basics", "#087f74", "constant display case call", "K ◉ ↳ ƒ"],
  ["範囲と選択", "Range & selection", "#3168c5", "in_range clamp select", "∈ ⊣ ?"],
  ["列挙", "Enums", "#906016", "enum_select enum_case", "≡ ⇢"],
  ["数値", "Math", "#3168c5", "add subtract multiply divide div_rem negate absolute reciprocal cast fixed_point", "+ − × ÷ % ± |x| 1/x ⇢ Q"],
  ["複素数", "Complex numbers", "#3168c5", "make_complex split_complex", "a+bi ℂ"],
  ["擬似乱数", "Pseudorandom", "#3168c5", "random_uniform rng_state", "⚄ ↻"],
  ["実関数", "Real functions", "#3168c5", [...realFunctions].join(" "), "xʸ √ log eˣ sin cos tan ∠ ≈ ⌈x⌉ ⌊x⌋"],
  ["比較", "Comparisons", "#3168c5", [...comparisonOps].join(" "), "= ≠ > < ≥ ≤"],
  ["論理演算", "Boolean logic", "#087f74", [...booleanOps].join(" "), "∧ ∨ ⊻ ¬"],
  ["集合", "Sets", "#087f74", "make_set set_count set_contains", "∪ # ∈"],
  ["真偽値配列", "Boolean tensors", "#087f74", "bool_tensor bool_all tensor_mask", "▦ ∀ ✓"],
  ["ビット演算", "Bitwise operations", "#3168c5", [...bitwiseOps, "bit_set"].join(" "), "& ^ ~ ⇥ ↻ ⌗ 01"],
  [
    "制御",
    "Control",
    "#904aba",
    "for_loop while_loop sequence history iterations collect branch text_branch",
    "↻ ⟳ ⇥ ⋯ # ⊕ ⑂ Aa",
  ],
  ["文字列", "Text", "#b35d18", "concat length byte_length text_replace text_case text_trim path", "ab # B ⇆ Aa ↦ ../"],
  [
    "UTF-8 とバイト列",
    "UTF-8 & bytes",
    "#a6550d",
    "utf8_encode utf8_decode text_slice byte_slice scalar_count utf8_size text_find to_bytes from_bytes",
    "→B B→ a… B… # B ⌕ ⇥ ⇤",
  ],
  ["配列構築", "Stack arrays", "#4365af", "tensor_stack tensor_stack_padded", "⊞ ▤"],
  ["配列", "Arrays", "#4365af", "array size index append sum array_trip_count", "[] # i + Σ N"],
  [
    "多次元配列",
    "Multidimensional arrays",
    "#4365af",
    "reshape nd_index tensor_shape tensor_count transpose tensor_fill tensor_replace tensor_reverse tensor_slice tensor_insert tensor_concat tensor_sort tensor_rotate tensor_unique tensor_delete tensor_split tensor_extrema tensor_find tensor_stride tensor_channels",
    "▦ ij [n] # T ▤ ↦ ⇆ ▧ ⊕ ∥ ⇅ ↷ ≠ − ⫶ ↕ ⌕ ⋯ ⇉",
  ],
  ["サブグラフ", "Subgraphs", "#087f74", "param port", "→ ⇉"],
];
for (const [, , color, keys, icons] of groups)
  keys
    .split(" ")
    .forEach((k, i) =>
      Object.assign(items.get(k), { color, icon: icons.split(" ")[i] }),
    );
const title = (k) =>
  ({
    acquire: t("模擬収録", "Virtual DAQ"),
    constant: t("定数", "Constant"),
    case: t("ケース", "Case"),
    display: t("表示", "Display"),
    call: t("サブグラフ", "Subgraph"),
    length: t("文字数", "Length"),
    byte_length: t("バイト数", "Byte length"),
    scalar_count: t("文字数 (u64)", "Scalar count (u64)"),
    utf8_size: t("UTF-8 バイト数 (u64)", "UTF-8 size (u64)"),
    text_slice: t("部分文字列", "Text slice"),
    text_find: t("文字列検索", "Find literal text"),
    tensor_find: t("配列内検索", "Find in tensor"),
    tensor_stack: t("配列構築（新しい軸）", "Stack along a new axis"),
    tensor_stack_padded: t("補完付き配列構築", "Stack with padding"),
    for_loop: "For",
    while_loop: "While",
  })[k] || t(items.get(k).ja, items.get(k).eng);
function el(parent, tag, text, cls) {
  const a = document.createElement(tag);
  if (text !== undefined) a.textContent = text;
  if (cls) a.className = cls;
  parent.append(a);
  return a;
}
function button(parent, text, fn, cls) {
  const b = el(parent, "button", text, cls);
  b.onclick = fn;
  return b;
}
function options(a, labels, index) {
  a.replaceChildren();
  labels.forEach((x, i) => a.add(new Option(x, i)));
  a.selectedIndex = index;
}
function icon(a, k) {
  a.style.setProperty("--c", items.get(k).color);
  el(a, "i", items.get(k).icon);
}
function fail(msg) {
  if (dbg.open) {
    dbg.error = msg;
    renderWatch();
  }
  $("report").className = "error";
  $("report").textContent = msg;
  $("status").textContent = "";
  dashboard();
}
function stop(completed=false) {
  if (job?.live) finishMonitor(completed);
  if (job) {
    if (job.waitDialog) {
      job.waitDialog.close();
      job.waitDialog.remove();
    }
    clearTimeout(job.timer);
    job.terminate();
    job = null;
    syncPanelMirror();
  }
  syncExecutionTools();
}
// A pause request still counts against the deadline until the worker
// acknowledges it. A cancellation must also restart the remaining budget.
function armRunTimer(worker) {
  worker.deadline = performance.now() + worker.remaining;
  worker.timer = setTimeout(() => {
    if (job !== worker || worker.pauseTicket) return;
    stop();
    fail(t("時間切れ", "Timeout"));
  }, worker.remaining);
}
function runControlStatus() {
  if (job?.stopping) return t("停止処理中…", "Stopping…");
  if (job?.pauseTicket) return t("一時停止中", "Paused");
  if (job?.pausePending) return t("一時停止待ち…", "Pausing…");
  return "";
}
function syncRunStatus() {
  // Only change the live status. Rebuilding the panel here loses focus.
  const label = runControlStatus();
  $("status").textContent = label || t("実行中…", "Running…");
  const panel = $("dashRunStatus");
  if (panel) panel.textContent = label || t("処理中…", "Working…");
  syncPanelMirror();
  syncExecutionTools();
}
function pauseRun() {
  if (!job?.cooperative || job.stopping || composing || job.pausePending) return;
  if (job.pauseTicket) {
    const resume = job.pauseTicket;
    job.pauseTicket = null;
    armRunTimer(job);
    job.postMessage({resume});
  } else {
    job.pausePending = true;
    job.postMessage({pause:true});
  }
  syncRunStatus();
}
function execute(run, buffer, fileName, save = false, restored = false, held = []) {
  stop();
  resetDebug();
  dbg.open = false;
  const source = held.length ? clone(project) : project;
  if (!save && !buffer) checkedWires = null;
  const redraw = !run && !save && !buffer ? drawKeepingRegionScroll : draw;
  if (held.length) {
    const pressed = new Set(held);
    for (const n of source.graph.nodes)
      if (pressed.has(n.id) && n.op.constant === false) n.op.constant = true;
  }
  const input = buffer || new TextEncoder().encode(str(source)).buffer;
  job = new Worker(workerUrl);
  const activeJob=job;
  if (run) job.sessionId = "R" + (++mirrorSequence);
  job.live=run && project.graph.nodes.some(n=>op(n)==="acquire");
  job.cooperative = !!(run && !job.live && !buffer && !save &&
    WebAssembly.Suspending && WebAssembly.promising);
  if(job.live) startMonitor();
  syncExecutionTools();
  result = null;
  trace = false;
  redraw();
  report();
  $("status").textContent = "…";
  job.onmessage = ({ data }) => {
    if(job!==activeJob)return;
    if (data.invalidResume) {
      if (!job.stopping) $("status").textContent = t("無効な続行要求です", "Invalid resume request");
      return;
    }
    if (data.paused) {
      if (job.stopping || !job.pausePending) return;
      job.pausePending = false;
      job.remaining = Math.max(0, job.deadline - performance.now());
      if (!job.remaining) {
        stop();
        return fail(t("時間切れ", "Timeout"));
      }
      clearTimeout(job.timer);
      job.pauseTicket = data.paused;
      syncRunStatus();
      return;
    }
    if(data.checkpoint) {
      if (!job.stopping && !job.pausePending) $("status").textContent = t("実行中…", "Running…");
      return;
    }
    if(data.frame){monitorFrame(data.frame);return;}
    stop(!data.error);
    if (data.error) {
      if (!run && !save && !buffer && data.wireIssue) rememberWireIssue(source, data.wireIssue);
      return fail(data.error);
    }
    if (activeJob.stopping) return fail(t("停止しました", "Stopped"));
    if (save) {
      downloadBytes(new TextEncoder().encode(data.document), name + ".onm");
      dirty = false;
      report();
      notifyProject(
        t("形式 2 · ダウンロードを開始しました", "v2 · Download requested"),
      );
      if (data.issue) fail(data.issue);
      return;
    }
    if (buffer) {
      load(JSON.parse(data.document), fileName);
      dirty = restored;
      notifyProject(
        restored
          ? t(
              "復元しました。ファイルに保存してください。",
              "Recovered. Save to a file.",
            )
          : data.sourceVersion === 1
            ? t(
                "形式 1 → 2 · 原本は変更していません",
                "v1 → v2 · Original unchanged",
              )
            : t("形式 2 を開きました", "Opened v2"),
      );
      if (data.issue) fail(data.issue);
    } else {
      result = data;
      if (held.length) result.held = held;
      if (activeJob.sessionId) mirrorSessions.set(result, activeJob.sessionId);
      redraw();
      report();
    }
  };
  job.onerror = (e) => {
    if (job !== activeJob) return;
    stop();
    fail(e.message);
  };
  job.remaining = job.live ? 90000 : 15000;
  armRunTimer(job);
  job.postMessage({ lang: t("ja", "en"), run, input, cooperative: job.cooperative, draft: save || !!buffer });
}
const workerUrl = URL.createObjectURL(
  new Blob([$("worker").textContent], { type: "text/javascript" }),
);
function report() {
  renderDebug();
  const a = $("report");
  a.replaceChildren();
  a.className = "";
  dashboard();
  $("trace").textContent = trace
    ? t("出力", "Outputs")
    : t("実行履歴", "Trace");
  $("status").textContent = result?.valid
    ? t("検証成功", "Valid")
    : result?.trace
      ? "✓ " + (result.ns / 1e6).toFixed(2) + " ms"
      : "";
  if (job) $("status").textContent = runControlStatus() || t("処理中…", "Working…");
  if (!result?.trace) {
    el(
      a,
      "small",
      result?.valid
        ? t("検証のみ完了", "Checked without execution")
        : t(
            "「実行」で表示ノードの値を確認できます。",
            "Run to see values from Display nodes.",
          ),
    );
    return;
  }
  if (result.held?.length)
    el(a, "small", heldSummary(result.held), "heldSummary");
  if (trace) {
    for (const m of result.trace.slice(0, 1000))
      el(
        a,
        "div",
        m.level + " · " + m.id + "   " + m.ns / 1000 + " µs",
        "result",
      );
    if (result.trace.length > 1000)
      el(a, "small", t("先頭1000件", "First 1000"));
  } else {
    for (const [key, val] of Object.entries(result.outputs)) {
      const d = el(a, "div", undefined, "result");
      el(d, "small", key);
      if (Array.isArray(val)) {
        button(d, t("波形を表示", "View waveform") + "  ·  " + val.length, () =>
          showDashboard(true),
        );
      }
      el(d, "b", brief(val));
      if (typeof val?.seconds === "string" && Number.isInteger(val.nanos)) {
        const open = button(d, t("地域別の日時", "Local date and time"), () => openTimeFormat(key, val));
        open.setAttribute("aria-haspopup", "dialog");
        if (!$("formatTime")) open.id = "formatTime";
      }
    }
    if (!Object.keys(result.outputs).length)
      el(a, "small", t("表示ノードがありません", "No Display nodes"));
  }
}
function snapshot() {
  return { project: clone(project), name, scope, trail: clone(frameTrail()) };
}
function record(stack, s) {
  stack.push(s);
  if (stack.length > 40) stack.shift();
}
function change(fn) {
  if (composing) return;
  const old = snapshot(),
    before = new Set(selected);
  try {
    fn();
    pruneWireRoutes(old.project);
    pruneInnerPositions(old.project);
    prunePanelPositions(old.project);
  } catch (e) {
    if (str(project) !== str(old.project)) {
      project = old.project;
      name = old.name;
      scope = old.scope;
      renderFrame.trail = old.trail;
      selected = before;
      render();
    }
    fail(e.message);
    return;
  }
  clearCycleWires();
  checkedWires = null;
  record(undo, old);
  redo = [];
  dirty = true;
  resetDebug();
  scheduleRecovery();
  stop();
  result = null;
  wire = null;
  render();
}
function travel(from, to) {
  if (!from.length || composing) return;
  checkedWires = null;
  record(to, snapshot());
  renderFrame.trail = clone(from.at(-1).trail || []);
  ({ project, name, scope } = from.pop());
  dirty = true;
  resetDebug();
  scheduleRecovery();
  stop();
  result = null;
  go(scope);
}
function go(i) {
  expandedLoop = null;
  scope = i;
  selected.clear();
  wire = null;
  fit();
  render();
}
function load(p, n) {
  checkedWires = null;
  $("callsDialog")?.close();
  $("cycleDialog")?.close();
  $("transferDialog")?.close();
  $("debugSettings")?.close();
  $("regressionDialog")?.close();
  $("reportDialog")?.close();
  $("rewireDialog")?.close();
  $("recursiveDialog")?.close();
  $("portHelpDialog")?.close();
  $("bindDialog")?.close();
  $("targetDialog")?.close();
  $("dependencyDialog")?.close();
  closePanelMirror();
  $("liveDAQ").hidden=true;
  resetPlugins();
  resetDebug(true);
  flushRecovery();
  resetFrames();
  name = n;
  project = clone(p);
  project.schema_version = 2;
  project.subgraphs ??= [];
  project.layout ??= {};
  undo = [];
  redo = [];
  dirty = false;
  result = null;
  stop();
  go(0);
  recoveryLoaded();
}
function palette() {
  const a = $("palette");
  a.replaceChildren();
  const query = paletteQuery($("search").value);
  for (const [ja, english, , keys] of groups) {
    const hits = keys
      .split(" ")
      .filter(k => paletteMatches(k, query));
    if (!hits.length) continue;
    el(a, "h4", t(ja, english));
    for (const k of hits) {
      const b = button(a, "", () => add(k));
      icon(b, k);
      paletteCaption(b, k);
      b.title = items.get(k).line;
      b.draggable = true;
      b.ondragstart = (e) => e.dataTransfer.setData("application/onm", k);
    }
  }
}
function render() {
  renderPlugins();
  renderConvert();
  renderMcp();
  document.documentElement.lang = t("ja", "en");
  for (const [id, ja, english] of [
    ["open", "開く", "Open"],
    ["save", "保存", "Save"],
    ["check", "検証", "Check"],
    ["lang", "EN", "日本語"],
    ["fit", "全体", "Fit"],
    ["results", "実行結果", "Results"],
    ["properties", "プロパティ", "Inspector"],
    ["paletteTitle", "ノード一覧", "Nodes"],
    ["diagram", "配線図", "Diagram"],
    ["front", "操作パネル", "Front panel"],
    ["split", "並べて表示", "Side by side"],
  ])
    $(id).textContent = t(ja, english);
  $("search").placeholder = t("検索  /  Search", "Search  /  検索");
  $("undo").disabled = !undo.length;
  $("redo").disabled = !redo.length;
  syncExecutionTools();
  options(
    $("example"),
    [name + "  ▾", t("＋ 新規", "＋ New"), ...Object.keys(examples)],
    0,
  );
  options(
    $("where"),
    [
      t("メイン", "Main"),
      ...defs().map((d) => "ƒ  " + d.id + " @" + d.version),
    ],
    scope,
  );
  renderFrame();
  renderTree();
  palette();
  draw();
  inspect();
  report();
}
function uid(base, list = nodes()) {
  let i = 1;
  while (list.some((n) => n.id === base + i)) i++;
  return base + i;
}
function starter(k) {
  const loop = k.endsWith("_loop"),
    test = k === "while_loop";
  const d = {
    id: uid("step", defs()),
    version: 1,
    output: "next",
    graph: {
      nodes: [
        { id: "state", op: { param: { index: 0, ty: "number" } } },
        ...(loop
          ? [{ id: "i", op: { param: { index: 1, ty: "number" } } }]
          : []),
        { id: "one", op: { constant: 1 } },
        { id: "next", op: "add", inputs: ["state", "one"] },
      ],
    },
  };
  if (test) {
    d.stop = "done";
    d.graph.nodes.push({ id: "done", op: "greater", inputs: ["next", "one"] });
  }
  defs().push(d);
  return ref(d);
}
function add(k, x, y, definition, initialConstant = 0, panelPoint) {
  if ($("caseFrame") || !items.has(k)) return;
  if (isBranch(k)) {
    if (composing || wire || drag || document.querySelector("dialog[open]")) return;
    addBranchStarter(k, x, y).catch(error => fail(error.message));
    return;
  }
  if (k === "acquire") return $("daqOpen").click();
  if (k === "param" && !scope)
    return fail(
      t("サブグラフ内で追加してください", "Add a parameter inside a subgraph"),
    );
  change(() => {
    const id = uid(k);
    let value = k;
    if (k === "pipeline")
      value = { pipeline: { capacity: 2, period_ms: 1, service_ms: 2, timeout_ms: 10, display_every: 3 } };
    if (k === "stream_tap") value = { stream_tap: { field: "latest" } };
    if (k === "periodic")
      value = { periodic: { mode: "boundary", period_us: 10000, offset_us: 3000 } };
    if (k === "timing_tap") value = { timing_tap: { field: "intervals" } };
    if (k === "inverse_trig") value = { inverse_trig: { function: "asin" } };
    if (k === "rng_state") value = { rng_state: { method: "splitmix64", version: 1, state: "0" } };
    if (k === "bit_set") value = { bit_set: { width: 8 } };
    if (k === "fixed_point") value = { fixed_point: { fraction_bits: 0 } };
    if (k === "div_rem") value = { div_rem: { rounding: "toward_zero" } };
    if (k === "cast") value = { cast: { dtype: "i32", rounding: "exact" } };
    if (k === "constant") value = { constant: initialConstant };
    if (hasBitDirection(k)) value = { [k]: { direction: "left" } };
    if (k === "collect") value = { collect: { accept: "" } };
    if (k === "array_trip_count") value = { array_trip_count: { shortest: false } };
    if (k === "in_range") value = { in_range: { include_lower: true, include_upper: true } };
    if (k === "reshape" || k === "tensor_fill") value = { [k]: { shape: ["2", "2"] } };
    if (k === "nd_index" || k === "tensor_replace") value = { [k]: { indices: ["1", "0"] } };
    if (k === "tensor_reverse" || k === "tensor_concat") value = { [k]: { axis: "0" } };
    if (k === "tensor_insert") value = { tensor_insert: { position: "1" } };
    if (k === "timestamp" || k === "split_timestamp") value = { [k]: { epoch: "unix1970" } };
    if (k === "path") value = { path: { style: "posix" } };
    if (k === "text_case") value = { text_case: { direction: "upper" } };
    if (k === "text_trim") value = { text_trim: { edge: "both" } };
    if (k === "bool_tensor") value = { bool_tensor: { shape: ["3"], values: [true, false, true] } };
    if (k === "tensor_channels") value = { tensor_channels: { count: "2" } };
    if (k === "tensor_delete") value = { tensor_delete: { start: "1", count: "2" } };
    if (k === "tensor_split") value = { tensor_split: { direction: "row", position: "0" } };
    if (k === "tensor_sort") value = { tensor_sort: { order: "ascending" } };
    if (k === "tensor_rotate") value = { tensor_rotate: { shift: "1" } };
    if (k === "tensor_slice") value = { tensor_slice: { starts: ["0", "1"], counts: [null, null] } };
    if (k === "enum_select" || k === "enum_case") value = enumStarter(k);
    if (k === "case")
      value = { case: { arms: { 測定開始: 20, Start: 20 }, default: 0 } };
    if (k === "param")
      value = {
        param: {
          index: nodes().filter((n) => op(n) === "param").length,
          ty: "number",
        },
      };
    if (k === "port") value = { port: { id: "" } };
    if (k === "call")
      value = {
        call: definition
          ? ref(definition)
          : defs().length
            ? ref(defs()[0])
            : starter(k),
      };
    if (k.endsWith("_loop"))
      value = {
        [k]: {
          body: starter(k),
          ...(k === "while_loop" ? { max_iterations: 100 } : {}),
        },
      };
    if (k === "sequence")
      value = { sequence: { steps: [starter(k), starter(k)] } };
    if (x === undefined) {
      x = ($("canvas").clientWidth / 2 - dx) / scale - 87;
      y = ($("canvas").clientHeight / 2 - dy) / scale - 40;
      while (
        [...positions().values()].some(
          (p) => Math.abs(p.x - x) < 24 && Math.abs(p.y - y) < 24,
        )
      ) {
        x += 28;
        y += 28;
      }
    }
    const old = positions();
    if (panelPoint) savePanelPosition(id, panelPoint);
    nodes().push({ id, op: value, inputs: [] });
    old.set(id, storedLoopPoint(x, y, old));
    storePositions(old);
    selected = new Set([id]);
  });
}
const params = (d) =>
  d?.graph.nodes
    .filter((n) => op(n) === "param")
    .sort((a, b) => a.op.param.index - b.op.param.index) || [];
const rankOneOps = new Set(["tensor_sort", "tensor_rotate", "tensor_unique", "tensor_delete", "tensor_extrema", "tensor_stride", "tensor_channels"]);
const extremaPorts = new Map([
  ["max_index", ["最大値の位置", "Maximum index"]],
  ["min", ["最小値", "Minimum"]],
  ["min_index", ["最小値の位置", "Minimum index"]],
]);
const hasRemovedPort = source => source && ["tensor_delete", "tensor_split"].includes(op(source));
const exactMatchHelp = () => t("格納値の完全一致・許容差なし", "Exact match on stored values, no tolerance");
function logicInputs(k) {
  if (hasBitDirection(k)) return ["x", "k"];
  if (k === "bit_extract") return ["x", "p", "n"];
  return k === "bool_not" || k === "bit_not" ? ["a"] : ["a", "b"];
}
const isStack = k => k === "tensor_stack" || k === "tensor_stack_padded";
const hasListPins = k => isStack(k) || k === "array_trip_count";
function listPort(k, index) {
  if (k === "array_trip_count") return "array" + index;
  if (k === "tensor_stack_padded" && index === 0) return "fill";
  return "item" + (k === "tensor_stack" ? index : index - 1);
}
const namedPorts = {
  collect: { inputs: ["loop"], output: "out" },
  iterations: { inputs: ["loop"], output: "out" },
  bit_set: { inputs: ["positions"], output: "out" },
  fixed_point: { inputs: ["raw"], output: "out" },
  timestamp: { inputs: ["seconds", "nanos"], output: "out" },
  split_timestamp: { inputs: ["timestamp"], output: "seconds" },
  make_complex: { inputs: ["real", "imaginary"], output: "out" },
  split_complex: { inputs: ["z"], output: "real" },
  random_uniform: { inputs: ["seed"], output: "out" },
  rng_state: { inputs: [], output: "out" },
  div_rem: { inputs: ["a", "b"], output: "quotient" },
  negate: { inputs: ["x"], output: "out" },
  absolute: { inputs: ["x"], output: "out" },
  power: { inputs: ["x", "y"], output: "out" },
  sqrt: { inputs: ["x"], output: "out" },
  log: { inputs: ["x", "b"], output: "out" },
  exp: { inputs: ["x"], output: "out" },
  sin: { inputs: ["x"], output: "out" },
  cos: { inputs: ["x"], output: "out" },
  tan: { inputs: ["x"], output: "out" },
  inverse_trig: { inputs: ["x"], output: "out" },
  round_even: { inputs: ["x"], output: "out" },
  ceil: { inputs: ["x"], output: "out" },
  floor: { inputs: ["x"], output: "out" },
  reciprocal: { inputs: ["x"], output: "out" },
  bool_tensor: { inputs: [], output: "out" },
  bool_all: { inputs: ["tensor"], output: "out" },
  tensor_mask: { inputs: ["tensor", "mask"], output: "out" },
  tensor_stride: { inputs: ["tensor", "start", "step"], output: "out" },
  tensor_channels: { inputs: ["tensor"], output: "ch0" },
  text_replace: { inputs: ["text", "needle", "replacement"], output: "text" },
  path: { inputs: ["input"], output: "out" },
  make_set: { inputs: ["tensor"], output: "out" },
  set_count: { inputs: ["set"], output: "out" },
  set_contains: { inputs: ["set", "value"], output: "out" },
  to_bytes: { inputs: ["tensor"], output: "out" },
  from_bytes: { inputs: ["bytes"], output: "out" },
  text_case: { inputs: ["text"], output: "text" },
  text_trim: { inputs: ["text"], output: "text" },
};
const caseDirections = { upper: ["大文字", "Uppercase"], lower: ["小文字", "Lowercase"] };
const trimEdges = { start: ["先頭", "Start"], end: ["末尾", "End"], both: ["両端", "Both ends"] };
function arithmeticRole(k, index) {
  if (index !== 0 && index !== 1) return;
  if (k === "divide") return index ? t("除数", "Divisor") : t("被除数", "Dividend");
  if (["add", "subtract", "multiply"].includes(k))
    return index ? t("右の値", "Right operand") : t("左の値", "Left operand");
}
function inputCaption(k, index) {
  const role = arithmeticRole(k, index);
  if (role) return role;
  if (k === "case" && !index) return t("キー (文字列)", "Key (text)");
  if (isBranch(k)) {
    if (index) return t("共通引数 ", "Shared argument ") + index;
    return k === "branch" ? t("条件 (真偽値)", "Condition (Boolean)") : t("キー (文字列)", "Key (text)");
  }
  if (k === "iterations" || k === "collect") return t("For ループの出力", "For loop output");
  if (k === "array_trip_count") return t("数値配列 ", "Number array ") + (index + 1);
  if (k === "tensor_stack") return t("数値または配列", "Number or tensor") + " · input=" + index;
  if (k === "tensor_stack_padded")
    return (index === 0 ? t("補完値 (数値)", "Fill value (number)") : t("配列 ", "Tensor ") + index) + " · input=" + index;
  if (k === "bit_set") return t("ビット位置 (1次元 u32 配列)", "Positions (rank-1 u32 tensor)");
  if (k === "fixed_point") return t("raw · 原値 (整数)", "raw · Raw integer");
  if (k === "timestamp") return [
    t("基準からの秒 (i64)", "Seconds since epoch (i64)"),
    t("秒未満のナノ秒 (u32)", "Subsecond nanoseconds (u32)"),
  ][index];
  if (k === "split_timestamp") return t("時刻 (UTC)", "Timestamp (UTC)");
  if (k === "make_complex") return [
    t("実部 (f32 / f64)", "Real part (f32 / f64)"),
    t("虚部 (f32 / f64)", "Imaginary part (f32 / f64)"),
  ][index];
  if (k === "split_complex") return t("z · 複素数", "z · Complex number");
  if (k === "random_uniform") return t("シード (u64) または前回の状態", "Seed (u64) or previous state");
  if (k === "div_rem") return [t("a · 被除数 (整数)", "a · Dividend (integer)"),
    t("b · 除数 (整数)", "b · Divisor (integer)")][index];
  if (k === "negate") return t("x · 符号付き整数または浮動小数点", "x · Signed integer or float");
  if (k === "absolute") return t("x · 数値", "x · Number");
  if (k === "power") return [t("x · 底 (f64)", "x · Base (f64)"), t("y · 指数 (f64)", "y · Exponent (f64)")][index];
  if (k === "log") return [t("x · 真数 (f64)", "x · Argument (f64)"), t("b · 底 (省略可、f64)", "b · Base (optional, f64)")][index];
  if (["sin", "cos", "tan"].includes(k)) return t("x · ラジアン (f64)", "x · Radians (f64)");
  if (realFunctions.has(k)) return "x · f64";
  if (k === "reciprocal") return "x · f64";
  if (k === "bool_all") return t("真偽値配列", "Boolean tensor");
  if (k === "tensor_mask") return [
    t("1次元の数値配列", "Rank-1 numeric tensor"),
    t("1次元の真偽値配列", "Rank-1 boolean mask"),
  ][index];
  if (k === "make_set") return t("1次元の整数または真偽値配列", "Rank-1 integer or boolean tensor");
  if (k === "set_count" || k === "set_contains")
    return index === 0 ? t("集合", "Set") : t("検索値 (要素と同じ型)", "Value (same type as elements)");
  if (k === "to_bytes") return t("1次元の u8 配列", "Rank-1 u8 tensor");
  if (k === "from_bytes") return t("バイト列 (Bytes)", "Byte sequence (Bytes)");
  if (k === "path") return t("パス文字列", "Path text");
  if (k === "text_case" || k === "text_trim") return t("文字列", "Text");
  if (k === "text_replace") return [
    t("原文", "Original text"), t("検索語 (空文字不可)", "Nonempty search text"),
    t("置換語 (空文字で削除)", "Replacement (empty to delete)"),
  ][index];
  if (k === "tensor_stride") return [
    t("1次元の数値配列", "Rank-1 numeric tensor"),
    t("開始位置 (0 起点・i64)", "Start (zero-based i64)"),
    t("間隔 (正の u64)", "Step (positive u64)"),
  ][index];
  if (booleanOps.has(k) || bitwiseOps.has(k)) {
    const id = logicInputs(k)[index];
    if (!id) return "";
    if (id === "x") return t("x · 符号なし整数", "x · Unsigned integer");
    if (id === "k") return k === "bit_shift" ? t("k · 移動量 (u64)", "k · Shift (u64)")
      : t("k · 回転量 (u64)", "k · Rotation (u64)");
    if (id === "p") return t("p · 開始位置 (u64)", "p · Start bit (u64)");
    if (id === "n") return t("n · ビット数 (u64)", "n · Bit count (u64)");
    return id + " · " + (booleanOps.has(k) ? t("真偽値", "Boolean") : t("整数", "Integer"));
  }
  if (k === "in_range" || k === "clamp")
    return [t("値", "Value"), t("下限", "Lower bound"), t("上限", "Upper bound")][index];
  if (k === "select")
    return [t("条件 (真偽値)", "Condition (boolean)"), t("真の場合", "If true"), t("偽の場合", "If false")][index];
  if (comparisonOps.has(k)) return [t("左辺", "Left operand"), t("右辺", "Right operand")][index];
  if (k === "tensor_find") return [
    t("1次元の数値配列", "Rank-1 numeric tensor"),
    t("検索値", "Search value") + " · " + exactMatchHelp(),
    t("開始位置 (0 起点・i64)", "Start (zero-based i64)"),
  ][index];
  if (k === "text_find") return [
    t("文字列", "Text"), t("検索語 (リテラル)", "Literal search text"),
    t("開始位置 (0 起点・Unicode スカラー・u64)", "Start (zero-based Unicode scalar index, u64)"),
  ][index];
  if (k === "tensor_split") return t("2次元の数値配列", "Rank-2 numeric tensor");
  if (rankOneOps.has(k)) return t("1次元の数値配列", "Rank-1 numeric tensor");
  if (k === "tensor_fill") return t("初期値", "Fill value");
  if (k === "tensor_replace") return [t("多次元配列", "Tensor"), t("置換値", "Replacement")][index];
  if (k === "tensor_reverse" || k === "tensor_slice") return t("多次元配列", "Tensor");
  if (k === "tensor_insert") return [t("元の配列", "Original tensor"), t("挿入する配列", "Tensor to insert")][index];
  if (k === "tensor_concat") return [t("先頭の配列", "First tensor"), t("後続の配列", "Second tensor")][index];
  if (k !== "byte_slice" && k !== "text_slice") return "";
  const bytes = k === "byte_slice";
  return [
    bytes ? t("バイト列", "Bytes") : t("文字列", "Text"),
    t("開始位置 (0 起点)", "Start (zero-based)"),
    bytes ? t("バイト数", "Byte count") : t("Unicode スカラー数", "Unicode scalar count"),
  ][index];
}
function count(n) {
  const k = op(n),
    size = n.inputs?.length || 0;
  if (["text_slice", "byte_slice", "text_find", "tensor_find", "in_range", "clamp", "select"].includes(k))
    return Math.max(size, 3);
  if (namedPorts[k]) return Math.max(size, namedPorts[k].inputs.length);
  if (comparisonOps.has(k)) return Math.max(size, 2);
  if (booleanOps.has(k) || bitwiseOps.has(k)) return Math.max(size, logicInputs(k).length);
  if (hasListPins(k)) return Math.max(size + 1, k === "tensor_stack" ? 1 : 2);
  if (k === "array") return size + 1;
  if (isBranch(k)) {
    let pins = 1;
    for (const r of branchDefinitions(n.op))
      pins = Math.max(pins, 1 + params(r).length);
    return Math.max(size, pins);
  }
  if (k === "call") return Math.max(size, params(lookup(n.op.call)).length);
  if (k.endsWith("_loop"))
    return Math.max(
      size,
      params(lookup(n.op[k].body)).length - (k === "while_loop" ? 1 : 0),
    );
  return Math.max(
    size,
    ["constant", "param", "acquire", "enum_select"].includes(k)
      ? 0
      : [
            "add",
            "multiply",
            "divide",
            "subtract",
            "tensor_replace",
            "tensor_insert",
            "tensor_concat",
            "index",
            "append",
            "concat",
          ].includes(k)
        ? 2
        : 1,
  );
}
const height = (n) => Math.max(92, count(n) * 24 + 18);
const layoutKey = () => (scope ? str(ref(current())) : "main");
function storePositions(map) {
  project.layout.onm3 = {
    ...project.layout.onm3,
    [layoutKey()]: Object.fromEntries(map),
  };
}
function alignLeft() {
  if (composing || selected.size < 2) return;
  const map = positions();
  const ids = [...selected].filter((id) => map.has(id));
  if (ids.length < 2) return;
  const x = Math.min(...ids.map((id) => map.get(id).x));
  const moved = ids.filter((id) => map.get(id).x !== x);
  if (!moved.length) return;
  change(() => {
    // Leave automatic positions and custom metadata on other nodes untouched.
    const saved = new Map(Object.entries(project.layout.onm3?.[layoutKey()] ?? {}));
    for (const id of moved)
      saved.set(id, { ...saved.get(id), x, y: map.get(id).y });
    storePositions(saved);
  });
}
function positions() {
  const map = new Map(),
    cols = new Map(),
    bottom = new Map(),
    saved = project.layout.onm3?.[layoutKey()];
  const list = nodes();
  for (let i = 0; i <= list.length; i++) {
    let progress = false;
    for (const n of list) {
      if (map.has(n.id)) continue;
      const deps = (n.inputs || []).filter(Boolean);
      if (i < list.length && deps.some((d) => !cols.has(d))) continue;
      const col = deps.reduce(
        (v, d) => Math.max(v, (cols.get(d) ?? -1) + 1),
        0,
      );
      cols.set(n.id, col);
      const y = bottom.get(col) || 0;
      const pos = saved?.[n.id];
      map.set(
        n.id,
        Number.isFinite(pos?.x) && Number.isFinite(pos?.y)
          ? { x: pos.x, y: pos.y }
          : { x: col * 234, y },
      );
      bottom.set(col, y + height(n) + 40);
      progress = true;
    }
    // Duplicate IDs share a map entry. The final pass must still terminate.
    if (map.size === list.length || i === list.length) break;
    if (!progress) i = list.length - 1;
  }
  return map;
}
function transform() {
  $("world").style.transform =
    "translate(" + dx + "px," + dy + "px) scale(" + scale + ")";
  $("zoom").textContent = Math.round(scale * 100) + "%";
}
function fit() {
  const m = viewPositions(),
    a = $("canvas");
  let l = Infinity,
    r = -Infinity,
    top = Infinity,
    b = -Infinity;
  for (const n of nodes()) {
    const { x, y } = m.get(n.id);
    l = Math.min(l, x);
    r = Math.max(r, x + viewWidth(n));
    top = Math.min(top, y);
    b = Math.max(b, y + viewHeight(n));
  }
  const routes = project.layout.wireRoutes?.[layoutKey()];
  if (routes) {
    for (const n of nodes()) {
      for (const [i, source] of (n.inputs || []).entries()) {
        if (!m.has(source)) continue;
        for (const p of wirePoints(source, n.id, i)) {
          l = Math.min(l, p.x);
          r = Math.max(r, p.x);
          top = Math.min(top, p.y);
          b = Math.max(b, p.y);
        }
      }
    }
  }
  for (const p of annotationItems()) {
    l = Math.min(l, p.x);
    r = Math.max(r, p.x + 216);
    top = Math.min(top, p.y);
    b = Math.max(b, p.y + 136);
  }
  const border = loopBorder(m);
  if (border) {
    l = border.x - 56;
    r = border.x + border.w + 56;
    top = border.y;
    b = border.y + border.h;
  }
  scale = Number.isFinite(l)
    ? Math.min(
        1.15,
        (a.clientWidth - 76) / (r - l),
        (a.clientHeight - 106) / (b - top),
      )
    : 1;
  dx = Number.isFinite(l) ? (a.clientWidth - (l + r) * scale) / 2 : 0;
  dy = Number.isFinite(l) ? (a.clientHeight - 30 - (top + b) * scale) / 2 : 0;
  transform();
}
function zoom(f) {
  const a = $("canvas"),
    next = Math.min(2, Math.max(0.12, scale * f));
  dx = a.clientWidth / 2 + ((dx - a.clientWidth / 2) * next) / scale;
  dy = a.clientHeight / 2 + ((dy - a.clientHeight / 2) * next) / scale;
  scale = next;
  transform();
}
function path(x, y, u, v, cls) {
  const p = document.createElementNS("http://www.w3.org/2000/svg", "path"),
    d = Math.max(35, Math.abs(x - u) / 2);
  p.setAttribute(
    "d",
    "M" +
      x +
      " " +
      y +
      " C" +
      (x + d) +
      " " +
      y +
      " " +
      (u - d) +
      " " +
      v +
      " " +
      u +
      " " +
      v,
  );
  p.setAttribute("class", cls);
  $("wires").append(p);
  return p;
}
const pinY = (n, i) => loopExpanded(n) && n.op.for_loop && i === 0 ? 57 :
  viewHeight(n) / 2 + (i - (count(n) - 1) / 2) * 24;
let paintWireType;
function lines(m) {
  $("wires").replaceChildren();
  loopBorderWires(m);
  const fanout = new Map(), runs = [];
  const byId = new Map(nodes().map((n) => [n.id, n]));
  const pivot = expandedLoop && m.get(expandedLoop.id);
  const frame = pivot && {
    id: expandedLoop.id, left: pivot.x, top: pivot.y,
    right: pivot.x + viewWidth(expandedLoop), bottom: pivot.y + viewHeight(expandedLoop),
    obstacles: [],
  };
  if (frame) {
    frame.obstacles = nodes().filter(n => n !== expandedLoop).map(n => {
      const {x, y} = m.get(n.id);
      const right = x + viewWidth(n), bottom = y + viewHeight(n);
      const dx = Math.max(0, frame.left - right, x - frame.right);
      const dy = Math.max(0, frame.top - bottom, y - frame.bottom);
      return {id:n.id, left:x, top:y, right, bottom, distance:dx * dx + dy * dy};
    }).sort((a,b) => a.distance - b.distance || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0)).slice(0,64);
  }
  for (const n of nodes()) {
    const { x, y } = m.get(n.id);
    for (const [i, id] of (n.inputs || []).entries()) {
      if (!id) continue;
      const p = m.get(id);
      if (!p) {
        missingInputStub(n.id, i, id, x, y + pinY(n, i));
      } else {
        const edge = path(
          p.x + viewWidth(byId.get(id)),
          p.y + viewHeight(byId.get(id)) / 2,
          x,
          y + pinY(n, i),
          !dbg.open && result?.trace ? "flow" : "",
        );
        paintWireType(edge, id);
        edge.dataset.source = id;
        edge.dataset.target = n.id;
        edge.dataset.index = i;
        paintCycleWire(edge, n, id, i, "input");
        paintWireIssue(edge, n, i);
        const points = routePath(edge, id, n.id, i, p.x + viewWidth(byId.get(id)), p.y + viewHeight(byId.get(id)) / 2, x, y + pinY(n,i),
          {top:p.y, bottom:p.y + viewHeight(byId.get(id))}, {top:y, bottom:y + viewHeight(n)});
        if (points) {
          if (!fanout.has(id)) fanout.set(id, {kind:edge.dataset.wireKind, paths:[]});
          runs.push({edge, points});
          fanout.get(id).paths.push(points);
        }
      }
    }
    for (const [i, id] of (n.after || []).entries()) {
      const p = m.get(id);
      if (p) {
        let edge;
        if (x === p.x) {
          edge = document.createElementNS(
            "http://www.w3.org/2000/svg",
            "path",
          );
          edge.setAttribute(
            "d",
            "M" + (x + 87) + " " + (p.y + viewHeight(byId.get(id))) + "V" + y,
          );
          edge.setAttribute("class", "order");
          $("wires").append(edge);
        } else edge = path(p.x + viewWidth(byId.get(id)), p.y + 18, x, y + 18, "order");
        paintCycleWire(edge, n, id, i, "after", p, {x, y});
      }
    }
  }
  separateWireLanes(runs);
  if (frame) bypassExpandedFrame(runs, frame);
  drawJunctions(fanout);
}
function isBitSetValue(value) {
  return Number.isInteger(value?.width) && typeof value.bits === "string";
}
const timestampEpochs = new Map([["unix1970", "1970-01-01 00:00 UTC"], ["legacy1904", "1904-01-01 00:00 UTC"]]);
const pathStyles = new Map([["posix", "POSIX"], ["windows", "Windows"]]);
function isPathValue(value) {
  return pathStyles.has(value?.style) && typeof value.text === "string" && typeof value.absolute === "boolean";
}
function bytesPreview(bytes, length = bytes.length) {
  const preview = length > 64
    ? "[" + bytes.slice(0, 32).join(",") + ",…," + bytes.slice(-32).join(",") + "]"
    : str(bytes);
  return preview + " · " + length + t(" バイト", length === 1 ? " byte" : " bytes");
}
function isSetValue(value) {
  return value !== null && typeof value === "object" &&
    ((Object.hasOwn(value, "set") && Array.isArray(value.set?.values)) ||
     (Object.hasOwn(value, "bool_set") && Array.isArray(value.bool_set)));
}
function setPreview(dtype, values, length = values.length) {
  const entries = length > 16 ? [...values.slice(0, 8), "…", ...values.slice(-8)] : values;
  return "Set<" + dtype + "> {" + entries.join(", ") + "} · " + length +
    t(" 要素", length === 1 ? " element" : " elements");
}
function brief(value) {
  if (isSetValue(value))
    return Object.hasOwn(value, "bool_set") ? setPreview("bool", value.bool_set)
      : setPreview(value.set.dtype, value.set.values);
  if (Array.isArray(value?.bytes)) return bytesPreview(value.bytes);
  // Seconds are a signed i64 string. Keep the nonnegative fraction separate, even before 1970.
  if (typeof value?.seconds === "string" && Number.isInteger(value.nanos))
    return t("Unix 秒 ", "Unix seconds ") + value.seconds + " + " + value.nanos + " ns";
  if (isPathValue(value)) {
    const kind = value.absolute ? t("絶対パス", "Absolute path") : t("相対パス", "Relative path");
    const chars = Array.from(value.text.slice(0, 513));
    const preview = chars.length > 256 ? chars.slice(0, 256).join("") + "…" : value.text;
    return pathStyles.get(value.style) + " · " + kind + " · " + preview;
  }
  if (isBitSetValue(value)) {
    const bits = value.bits;
    const preview = bits.length > 64 ? bits.slice(0, 32) + "…" + bits.slice(-32) : bits;
    return preview + " · " + value.width + t(" ビット", value.width === 1 ? " bit" : " bits");
  }
  if (Object.is(value, -0)) return "-0";
  if (value?.method === "splitmix64" && value.version === 1 && typeof value.state === "string")
    return "SplitMix64 v1 · " + value.state;
  if (value && Object.hasOwn(value, "index"))
    return value.index === null ? t("未検出", "Not found") : t("位置 ", "Index ") + value.index;
  if (Array.isArray(value?.shape) && (value.data?.dtype || Array.isArray(value.values))) {
    const shape = value.shape.length > 8 ? brief(value.shape) : value.shape.join(" × ");
    return shape + " · " + (value.data ? brief(value.data) : "bool · " + brief(value.values));
  }
  if (value?.dtype && typeof value.decimal === "string" && typeof value.raw === "string")
    return value.decimal + " · " + value.dtype + " · f=" + value.fraction_bits + t(" · 原値 ", " · raw ") + value.raw;
  if (value?.dtype && typeof value.real === "string" && typeof value.imaginary === "string")
    return value.dtype + " · " + t("実部 ", "Real ") + value.real + " · " + t("虚部 ", "Imaginary ") + value.imaginary;
  if (value?.dtype) return value.dtype + " · " + (value.value ?? brief(value.values));
  if (Array.isArray(value) && value.length > 8)
    return "[" + value.slice(0, 6).map(x => Object.is(x, -0) ? "-0" : x).join(", ") + ", …] × " + value.length;
  return str(value);
}
function describe(n) {
  const k = op(n);
  if (k === "acquire") {
    const a=n.op.acquire;
    return (a?.plan?.channels?.[a.channel]||"?")+" · "+(a?.plan?.hz||"?")+" Hz";
  }
  if (k === "pipeline") {
    const { capacity, period_ms, service_ms } = n.op.pipeline;
    return t("容量 ", "Capacity ") + capacity + " · " + period_ms + " → " + service_ms + " ms";
  }
  if (k === "stream_tap") return tapFields()[n.op.stream_tap.field];
  if (k === "periodic") {
    const { mode, period_us } = n.op.periodic;
    return waitModes()[mode] + " · " + period_us + " µs";
  }
  if (k === "timing_tap") return timingFields()[n.op.timing_tap.field];
  if (k === "inverse_trig") return n.op.inverse_trig.function + "(x) → rad";
  if (k === "log") return n.inputs?.[1] ? "logᵦ(x)" : "ln(x)";
  if (k === "cast") return "→ " + n.op.cast.dtype;
  if (k === "bit_set") return t("幅 ", "Width ") + n.op.bit_set.width;
  if (k === "fixed_point") return "raw × 2^(−" + n.op.fixed_point.fraction_bits + ")";
  if (k === "div_rem")
    return n.op.div_rem.rounding === "floor" ? t("負の無限大方向", "Floor") : t("ゼロ方向", "Toward zero");
  if (k === "timestamp" || k === "split_timestamp")
    return timestampEpochs.get(n.op[k].epoch) ?? t("基準未設定", "Missing epoch");
  if (k === "path") return pathStyles.get(n.op.path.style) ?? t("未対応の書式", "Unsupported style");
  if (k === "text_case") return t(...caseDirections[n.op.text_case.direction]);
  if (k === "text_trim") return t(...trimEdges[n.op.text_trim.edge]);
  if (hasBitDirection(k)) return n.op[k].direction === "left" ? t("← 左", "← Left") : t("右 →", "Right →");
  if (k === "collect") return (n.op.collect.value === "" ? t("未解決", "Unresolved")
    : n.op.collect.value ?? t("主出力", "Main output")) +
    " · " + t("条件 ", "If ") + (n.op.collect.accept || "—");
  if (k === "array_trip_count") return n.op.array_trip_count.shortest
    ? t("最短の長さ", "Shortest length") : t("同じ長さのみ", "Equal lengths only");
  if (k === "in_range") {
    const { include_lower = true, include_upper = true } = n.op.in_range;
    return (include_lower ? "[" : "(") + t("下限, 上限", "Lower, Upper") + (include_upper ? "]" : ")");
  }
  if (k === "reshape" || k === "tensor_fill") {
    const { shape } = n.op[k];
    return shape.length > 8 ? brief(shape) : shape.join(" × ");
  }
  if (k === "nd_index" || k === "tensor_replace") return brief(n.op[k].indices);
  if (k === "tensor_reverse" || k === "tensor_concat") return t("軸 ", "Axis ") + n.op[k].axis;
  if (k === "tensor_insert") return t("位置 ", "Position ") + n.op.tensor_insert.position;
  if (k === "tensor_sort") return n.op.tensor_sort.order === "ascending" ? t("昇順", "Ascending") : t("降順", "Descending");
  if (k === "tensor_rotate") return t("移動量 ", "Shift ") + n.op.tensor_rotate.shift;
  if (k === "tensor_channels") return t("チャネル数 ", "Channels ") + n.op.tensor_channels.count + " · ch0";
  if (k === "tensor_delete") {
    const { start, count } = n.op.tensor_delete;
    return t("開始 ", "Start ") + start + t(" · 個数 ", " · Count ") + count;
  }
  if (k === "tensor_split") {
    const { direction, position } = n.op.tensor_split;
    return (direction === "row" ? t("行 ", "Row ") : t("列 ", "Column ")) + position;
  }
  if (k === "tensor_slice") {
    const { starts, counts } = n.op.tensor_slice;
    return t("開始 ", "Start ") + brief(starts) + t(" · 個数 ", " · Count ") + brief(counts);
  }
  if (k === "enum_select") {
    const { definition, selected } = n.op.enum_select;
    return enumCaption(definition.items, selected);
  }
  if (k === "enum_case") return n.op.enum_case.type_id + " · " + Object.keys(n.op.enum_case.arms).length + t(" ケース", " cases");
  if (k === "rng_state") return brief(n.op.rng_state);
  if (k === "random_uniform") return "SplitMix64 v1 · [0, 1)";
  if (k === "bool_tensor") return brief(n.op.bool_tensor);
  if (k === "constant") return brief(n.op.constant);
  if (k === "display" && !scope && result?.outputs)
    return brief(result.outputs[n.id]);
  if (k === "branch") return t("真 / 偽", "True / False");
  if (k === "text_branch") return Object.keys(n.op.text_branch.arms).length +
    t(" ケース + 既定", " cases + default");
  if (k === "call") return n.op.call.id + " @" + n.op.call.version;
  if (k === "param") {
    const { index, ty } = n.op.param;
    if (ty?.tensor) return "#" + index + " · " + ty.tensor.dtype + " · " + ty.tensor.rank + "D";
    return "#" + index + " · " + (ty?.scalar || (ty?.vector ? "[" + ty.vector + "]" : ty));
  }
  if (k === "port") return n.op.port.id;
  if (k === "case")
    return Object.keys(n.op.case.arms).length + t(" ケース", " cases");
  return items.get(k).sig;
}
function draw() {
  paintWireType = diagramWireTypes(current());
  const m = viewPositions(),
    a = $("nodes");
  a.replaceChildren();
  drawLoopBorder(m);
  lines(m);
  $("hint").textContent = wire
    ? t("入力端子を選択 · Esc で取消", "Choose input · Esc to cancel")
    : t(
        "出力 → 入力で配線  ·  Shift＋ドラッグで範囲選択  ·  空白をドラッグで移動",
        "Output → input  ·  Shift-drag to select  ·  Drag background to pan",
      );
  for (const n of nodes()) {
    const k = op(n),
      { x, y } = m.get(n.id),
      b = el(
        a,
        "div",
        undefined,
        "node" + (selected.has(n.id) ? " selected" : ""),
      );
    b.dataset.id = n.id;
    b.style.cssText =
      "left:" + x + "px;top:" + y + "px;height:" + viewHeight(n) + "px";
    b.style.setProperty("--c", items.get(k).color);
    const header = el(b, "div", undefined, "nodeTitle");
    icon(header, k);
    const labels = n.label?.split(" / ");
    el(
      header,
      "span",
      labels?.length === 2 ? t(...labels) : n.label || title(k),
    );
    el(b, "div", describe(n), "value");
    b.title =
      n.id + " · " + title(k) + "\n" + (n.label || "") + "\n" + describe(n);
    loopToggle(b, header, n);
    const callPin = k === "call" ? callPinInfo(n.op.call) : null;
    function pin(i, out) {
      const p = el(
        b,
        "button",
        "",
        out
          ? "pin out" + (wire === n.id ? " armed" : "")
          : "pin" + (n.inputs?.[i] ? " connected" : ""),
      );
      p.style.top = (out ? viewHeight(n) / 2 : pinY(n, i)) - 8 + "px";
      const role = !out && arithmeticRole(k, i);
      if (role) {
        const source = n.inputs?.[i];
        p.title = "#" + (i + 1) + " " + role + " · " + t("要求型 数値", "Expected numeric") +
          (source ? t(" · 接続元 ", " · Source ") + source : "");
      } else {
        p.title = out
          ? t("出力", "Output")
          : ["#" + (i + 1), inputCaption(k, i), n.inputs?.[i] || items.get(k).sig].filter(Boolean).join(" ");
      }
      if (booleanOps.has(k) || bitwiseOps.has(k) || namedPorts[k] || hasListPins(k)) {
        const id = out ? (namedPorts[k]?.output ?? "out")
          : hasListPins(k) ? listPort(k, i) : (namedPorts[k]?.inputs ?? logicInputs(k))[i];
        if (id) p.dataset.port = id;
        if (out) p.title = id + " · " + p.title;
        p.setAttribute("aria-label", p.title);
      }
      if (!out && k === "tensor_find" && i === 0) p.title += " · " + exactMatchHelp();
      p.onpointerdown = (e) => {
        if (e.button !== 0 || composing || e.defaultPrevented) return;
        e.stopPropagation();
        if (out) {
          wire = wire === n.id ? null : n.id;
          draw();
        } else if (wire) connect(n, i, wire);
      };
      p.onpointerup = (e) => {
        if (!out && wire && e.button === 0 && !composing && !e.defaultPrevented)
          connect(n, i, wire);
      };
      paintWireType(p, out ? n.id : n.inputs?.[i], out);
      if (callPin) callPin(p, i, out, out ? null : n.inputs?.[i]);
      if (!out) {
        p.dataset.index = i;
        const source = n.inputs?.[i];
        if (source && !m.has(source)) {
          p.classList.add("missingSource");
          p.setAttribute("aria-invalid", "true");
          p.title += "\n" + missingInputHint(source);
          p.setAttribute("aria-label", p.title);
        }
        paintCycleWire(p, n, source, i, "input");
        paintWireIssue(p, n, i);
      }
    }
    pin(0, true);
    for (let i = 0; i < count(n); i++) pin(i, false);
    b.onpointerdown = (e) => {
      if (e.button !== 0 || composing || e.defaultPrevented) return;
      e.stopPropagation();
      const preserve =
        selected.size === 1 && selected.has(n.id) && !e.shiftKey && !e.ctrlKey;
      if (e.shiftKey || e.ctrlKey) {
        if (selected.has(n.id)) selected.delete(n.id);
        else selected.add(n.id);
      } else if (!selected.has(n.id)) selected = new Set([n.id]);
      for (const c of a.children)
        c.classList.toggle("selected", selected.has(c.dataset.id));
      if (!preserve) inspect();
      drag = { x: e.clientX, y: e.clientY, m };
    };
    b.ondblclick = () => {
      if (isBranch(k)) {
        const target = branchNavigationTarget(n);
        if (target) openBranchFrame(n, target);
        return;
      }
      if (k === "call") {
        if (b.isConnected) openCallFrame(n, lookup(n.op.call));
        return;
      }
      if (openFrame(n)) return;
      const r = n.op[k]?.body || n.op.sequence?.steps[0];
      if (lookup(r)) go(defs().indexOf(lookup(r)) + 1);
    };
  }
  renderAnnotations();
  paintDebug();
}
// Compact only removed list items. The fill pin is fixed, even when unwired.
// Shift each surviving route with its item, including repeated source IDs.
function disconnectInputs(n, remove) {
  const k = op(n);
  const inputs = [];
  const routes = hasListPins(k) && project.layout.wireRoutes?.[layoutKey()];
  for (const [index, source] of (n.inputs || []).entries()) {
    if (remove(source, index)) {
      if (!hasListPins(k) || (k === "tensor_stack_padded" && index === 0)) inputs.push("");
      continue;
    }
    if (routes && index !== inputs.length && source) {
      const from = str([source, n.id, index]), to = str([source, n.id, inputs.length]);
      if (Object.hasOwn(routes, from)) routes[to] = routes[from];
      else delete routes[to];
    }
    inputs.push(source);
  }
  while (inputs.length && !inputs.at(-1)) inputs.pop();
  n.inputs = inputs;
}

function connect(n, i, id) {
  if (["iterations", "collect"].includes(op(n)) && id && !node(id)?.op.for_loop)
    return fail(t("For ループの出力に直接接続してください。", "Connect directly to a For loop output."));
  if (op(n) === "enum_case" && id) {
    const source = node(id)?.op.enum_select;
    if (!source)
      return fail(t("列挙選択の出力に直接接続してください。", "Connect directly to an Enum selector."));
    if (source.definition.type_id !== n.op.enum_case.type_id)
      return fail(t("列挙の型 ID が一致しません。", "The enum type IDs do not match."));
  }
  if (op(n) === "timing_tap" && id && !node(id)?.op.periodic)
    return fail(t("周期実行ノードの出力に直接接続してください。", "Connect directly to a Periodic loop output."));
  if (op(n) === "stream_tap" && id && !node(id)?.op.pipeline)
    return fail(t("生産者・消費者ノードの出力に直接接続してください。", "Connect directly to a Producer–Consumer output."));
  if (id === n.id)
    return fail(t("自己接続はできません", "Cannot wire to itself"));
  change(() => {
    if (!id) return disconnectInputs(n, (_, index) => index === i);
    const a = (n.inputs ??= []);
    while (a.length <= i) a.push("");
    a[i] = id;
    // Only initialize a blank port. Rewiring a named subgraph export must preserve its ID.
    if (i === 0 && id && n.op.port?.id === "") {
      const source = node(id);
      if (hasRemovedPort(source)) n.op.port.id = "removed";
      if (source?.op === "tensor_extrema") n.op.port.id = "max_index";
      if (source?.op === "tensor_stack_padded") n.op.port.id = "valid";
      if (source?.op.split_timestamp) n.op.port.id = "nanos";
      if (source?.op === "split_complex") n.op.port.id = "imaginary";
      if (source?.op === "random_uniform") n.op.port.id = "state";
      if (source?.op.div_rem) n.op.port.id = "remainder";
      if (source?.op === "text_replace") n.op.port.id = "count";
      if (source?.op === "tensor_mask") n.op.port.id = "indices";
      if (source?.op.tensor_channels && channelCount(source.op.tensor_channels.count) > 1)
        n.op.port.id = "ch1";
    }
    while (a.length && !a.at(-1)) a.pop();
  });
}
$("canvas").onpointerdown = (e) => {
  if (e.button || composing || e.defaultPrevented) return;
  selected.clear();
  wire = null;
  draw();
  inspect();
  drag = { x: e.clientX, y: e.clientY, dx, dy };
};
window.onpointermove = (e) => {
  if (wire && !drag) {
    const m = viewPositions(),
      source = node(wire),
      r = $("canvas").getBoundingClientRect();
    if (!source) return;
    lines(m);
    if (dbg.open) paintDebug();
    const pos = m.get(wire);
    path(
      pos.x + viewWidth(source),
      pos.y + viewHeight(source) / 2,
      (e.clientX - r.left - dx) / scale,
      (e.clientY - r.top - dy) / scale,
      "preview",
    );
  }
  if (!drag) return;
  const x = e.clientX - drag.x,
    y = e.clientY - drag.y;
  if (!drag.m) {
    dx = drag.dx + x;
    dy = drag.dy + y;
    return transform();
  }
  if (!drag.next && Math.hypot(x, y) < 3) return;
  const next = (drag.next = new Map(drag.m));
  for (const b of $("nodes").children) {
    const id = b.dataset.id;
    if (!selected.has(id)) continue;
    const p = drag.m.get(id),
      q = { x: p.x + x / scale, y: p.y + y / scale };
    next.set(id, q);
    b.style.left = q.x + "px";
    b.style.top = q.y + "px";
  }
  drawLoopBorder(next);
  lines(next);
  paintDebug();
};
window.onpointerup = (e) => {
  const origin = drag?.m;
  const m = drag?.next;
  drag = null;
  if (!m) return;
  const r = $("canvas").getBoundingClientRect();
  if (e.clientX < r.left || e.clientX >= r.right ||
      e.clientY < r.top || e.clientY >= r.bottom) {
    draw();
    return;
  }
  if (expandedLoop) {
    // Translate only explicitly moved nodes back into the stored coordinate system.
    const raw = positions();
    const saved = new Map(Object.entries(project.layout.onm3?.[layoutKey()] ?? {}));
    for (const id of selected) {
      if (!raw.has(id) || !origin.has(id)) continue;
      const a = origin.get(id), b = m.get(id), p = raw.get(id);
      saved.set(id, { ...saved.get(id), x:p.x + (b.x-a.x), y:p.y + (b.y-a.y) });
    }
    return change(() => storePositions(saved));
  }
  change(() => storePositions(m));
};
window.onpointercancel = () => {
  // Native palette drags cancel the pointer but never start a canvas
  // drag. Rebuilding the canvas here would reset the target scroll offset.
  if (!drag) return;
  drag = null;
  draw();
};
$("canvas").ondragover = (e) => e.preventDefault();
$("canvas").ondrop = (e) => {
  e.preventDefault();
  const r = $("canvas").getBoundingClientRect();
  add(
    e.dataTransfer.getData("application/onm"),
    (e.clientX - r.left - dx) / scale - 87,
    (e.clientY - r.top - dy) / scale - 46,
  );
};
function typeOf(d, id, seen = new Map()) {
  const n = seen.resolveNode ? seen.resolveNode(d, id) : d?.graph.nodes.find((n) => n.id === id);
  if (seen.get(n)) return seen.get(n);
  if (!n || seen.has(n))
    throw Error(t("配線を確認してください", "Check input wiring"));
  seen.set(n, null);
  const ty = inferType(d, n, seen);
  seen.set(n, ty);
  return ty;
}
function scalarKind(ty) {
  return ty === "number" ? "f64" : ty.scalar;
}
function isSetType(ty) {
  return ty === "bool_set" || (typeof ty === "object" && ty !== null && Object.hasOwn(ty, "set") &&
    numericKinds.includes(ty.set) && !ty.set.startsWith("f"));
}
function bitSetWidth(width) {
  if (!Number.isInteger(width) || width < 1 || width > 1000000)
    throw Error(t("ビット幅は 1～1000000 の整数で指定してください。",
      "Enter an integer width between 1 and 1,000,000 bits."));
  return width;
}

function checkFractionBits(bits, width) {
  if (!Number.isInteger(bits) || bits < 0 || bits >= width)
    throw Error(t("小数部ビット数は 0 以上 " + width + " 未満の整数にしてください。",
      "Fractional bits must be an integer from 0 to " + (width - 1) + "."));
}
// String type tags inherit String.prototype.fixed in browsers.
function isFixedType(ty) {
  return typeof ty === "object" && ty !== null && Object.hasOwn(ty, "fixed");
}
function fixedType(input, bits) {
  const dtype = scalarKind(input);
  if (!numericKinds.includes(dtype) || dtype.startsWith("f"))
    throw Error(t("原値には符号付きまたは符号なし整数を接続してください。",
      "Connect a signed or unsigned integer as the raw value."));
  checkFractionBits(bits, Number(dtype.slice(1)));
  return { fixed: { dtype, fraction_bits: bits } };
}

function stackType(d, n, seen) {
  const padded = op(n) === "tensor_stack_padded";
  const inputs = n.inputs || [];
  const invalid = i => Error("#" + (i + 1) + " · " + (padded
    ? t("補完値と同型で次元数の揃った配列を接続してください。",
        "Connect tensors with matching ranks and the fill value’s element type.")
    : t("同型の数値列または同型・同形の配列列を接続してください。",
        "Connect matching numeric scalars or tensors of the same type and shape.")));
  if (!inputs[0]) throw invalid(0);
  const first = typeOf(d, inputs[0], seen);
  const dtype = scalarKind(first) ?? first.tensor?.dtype;
  if (!numericKinds.includes(dtype) || (padded && first.tensor)) throw invalid(0);
  if (padded && !inputs[1]) throw invalid(1);
  let rank = first.tensor?.rank ?? 0;
  for (let i = 1; i < inputs.length; i++) {
    if (!inputs[i]) throw invalid(i);
    const ty = typeOf(d, inputs[i], seen);
    if (padded && i === 1) {
      if (!ty.tensor) throw invalid(i);
      rank = ty.tensor.rank;
    }
    if (rank ? ty.tensor?.dtype !== dtype || ty.tensor.rank !== rank : scalarKind(ty) !== dtype)
      throw invalid(i);
  }
  return { tensor: { dtype, rank: rank + 1 } };
}

function inferType(d, n, seen) {
  const k = op(n),
    v = n.op;
  if (k === "param") return v.param.ty;
  if (realFunctions.has(k)) {
    const arity = k === "log" && n.inputs?.length === 1 ? 1 : namedPorts[k].inputs.length;
    if (n.inputs?.length !== arity)
      throw Error(t("実関数の入力数を確認してください。", "Check the number of inputs to the real function."));
    for (const id of n.inputs)
      if (scalarKind(typeOf(d, id, seen)) !== "f64")
        throw Error(t("実関数には f64 を接続してください。", "Real functions require f64 inputs."));
    return "number";
  }
  if (k === "cast") return scalarType(v.cast.dtype);
  if (k === "timestamp" || k === "split_timestamp") {
    if (!timestampEpochs.has(v[k].epoch))
      throw Error(t("時刻の基準を選択してください。", "Select a timestamp epoch."));
    if (k === "timestamp") {
      if (n.inputs?.length !== 2 || scalarKind(typeOf(d, n.inputs[0], seen)) !== "i64" ||
          scalarKind(typeOf(d, n.inputs[1], seen)) !== "u32")
        throw Error(t("秒に i64、ナノ秒に u32 を接続してください。",
          "Connect i64 seconds and u32 nanoseconds."));
      return "timestamp";
    }
    if (n.inputs?.length !== 1 || typeOf(d, n.inputs[0], seen) !== "timestamp")
      throw Error(t("時刻を1つ接続してください。", "Connect one timestamp."));
    return scalarType("i64");
  }
  if (k === "make_set") {
    const ty = typeOf(d, n.inputs?.[0], seen);
    if (n.inputs.length === 1) {
      if (ty.bool_tensor?.rank === 1) return "bool_set";
      if (ty.tensor?.rank === 1 && isSetType({ set: ty.tensor.dtype })) return { set: ty.tensor.dtype };
    }
    throw Error(t("1次元の整数または真偽値配列を接続してください。",
      "Connect a rank-1 integer or boolean tensor."));
  }
  if (k === "set_count" || k === "set_contains") {
    const ty = typeOf(d, n.inputs?.[0], seen);
    if (!isSetType(ty) || n.inputs.length !== namedPorts[k].inputs.length)
      throw Error(t("集合と入力数を確認してください。", "Check the set and number of inputs."));
    if (k === "set_count") return scalarType("u64");
    const value = typeOf(d, n.inputs[1], seen);
    if (ty === "bool_set" ? value !== "bool" : scalarKind(value) !== ty.set)
      throw Error(t("検索値には集合の要素と同じ型を接続してください。",
        "Connect a value of the same type as the set elements."));
    return "bool";
  }
  if (k === "to_bytes") {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    if (n.inputs.length !== 1 || tensor?.rank !== 1 || tensor.dtype !== "u8")
      throw Error(t("1次元の u8 配列を接続してください。", "Connect a rank-1 u8 tensor."));
    return "bytes";
  }
  if (k === "from_bytes") {
    if (n.inputs?.length !== 1 || typeOf(d, n.inputs[0], seen) !== "bytes")
      throw Error(t("バイト列 (Bytes) を接続してください。", "Connect a byte sequence (Bytes)."));
    return { tensor: { dtype: "u8", rank: 1 } };
  }
  if (k === "path") {
    if (n.inputs?.length !== 1 || typeOf(d, n.inputs[0], seen) !== "text")
      throw Error(t("パス文字列を1つ接続してください。", "Connect one text input for the path."));
    return "path";
  }
  if (k === "bit_set") {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    if (n.inputs.length !== 1 || tensor?.rank !== 1 || tensor.dtype !== "u32")
      throw Error(t("ビット位置には1次元の u32 配列を接続してください。",
        "Connect a rank-1 u32 tensor for the bit positions."));
    return { bit_set: { width: bitSetWidth(v.bit_set.width) } };
  }
  if (k === "fixed_point") {
    if (n.inputs?.length !== 1)
      throw Error(t("原値を1つ接続してください。", "Connect one raw input."));
    return fixedType(typeOf(d, n.inputs[0], seen), v.fixed_point.fraction_bits);
  }
  if (k === "collect") {
    return checkCollect(collectBody(d, n), v.collect, seen);
  }
  if (k === "iterations") {
    if (n.inputs?.length !== 1 || !d.graph.nodes.find(source => source.id === n.inputs[0])?.op.for_loop)
      throw Error(t("For ループの出力に直接接続してください。", "Connect directly to a For loop output."));
    return "number";
  }
  if (k === "array_trip_count") {
    if ((n.inputs?.length || 0) < 2)
      throw Error(t("数値配列を2つ以上接続してください。", "Connect at least two number arrays."));
    for (const [i, id] of n.inputs.entries())
      if (!id || typeOf(d, id, seen) !== "array")
        throw Error("#" + (i + 1) + t(" に数値配列を接続してください。", " requires a number array."));
    return "number";
  }
  if (isStack(k)) return stackType(d, n, seen);
  if (k === "make_complex") {
    const kinds = [0, 1].map(i => scalarKind(typeOf(d, n.inputs?.[i], seen)));
    if (n.inputs.length !== 2 || !kinds.every(dtype => dtype === "f32" || dtype === "f64"))
      throw Error(t("実部と虚部には f32 または f64 を接続してください。",
        "Connect f32 or f64 values for the real and imaginary parts."));
    return { complex: kinds.includes("f64") ? "f64" : "f32" };
  }
  if (k === "split_complex") {
    const { complex } = typeOf(d, n.inputs?.[0], seen);
    if (n.inputs.length !== 1 || !["f32", "f64"].includes(complex))
      throw Error(t("複素数を接続してください。", "Connect a complex number."));
    return scalarType(complex);
  }
  if (k === "rng_state") {
    rngStateValue(v.rng_state, v.rng_state.state);
    return "rng_state";
  }
  if (k === "random_uniform") {
    const input = typeOf(d, n.inputs?.[0], seen);
    if (n.inputs.length !== 1 || (input !== "rng_state" && scalarKind(input) !== "u64"))
      throw Error(t("シード (u64) または前回の状態を接続してください。",
        "Connect a u64 seed or the previous state."));
    return "number";
  }
  if (k === "div_rem") {
    const common = promotedType(...[0, 1].map(i => typeOf(d, n.inputs?.[i], seen)));
    if (!common.scalar || common.scalar.startsWith("f"))
      throw Error(t("商と余りには共通の整数型が必要です。", "Quotient and remainder require a common integer type."));
    return common;
  }
  if (["negate", "absolute", "reciprocal"].includes(k)) {
    const dtype = scalarKind(typeOf(d, n.inputs?.[0], seen));
    if (!numericKinds.includes(dtype))
      throw Error(t("数値を接続してください。", "Connect a numeric scalar."));
    if (k === "negate" && dtype.startsWith("u"))
      throw Error(t("符号付き整数か浮動小数点数を接続してください。", "Connect a signed integer or float."));
    if (k === "reciprocal" && dtype !== "f64")
      throw Error(t("逆数には f64 が必要です。", "Reciprocal requires f64."));
    return scalarType(dtype);
  }
  if (comparisonOps.has(k) || k === "in_range") return "bool";
  if (k === "bool_tensor") return { bool_tensor: { rank: v.bool_tensor.shape.length } };
  if (k === "bool_all") {
    if (!typeOf(d, n.inputs?.[0], seen).bool_tensor)
      throw Error(t("真偽値配列を接続してください。", "Connect a boolean tensor."));
    return "bool";
  }
  if (k === "tensor_mask") {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    const mask = typeOf(d, n.inputs?.[1], seen).bool_tensor;
    if (tensor?.rank !== 1 || !numericKinds.includes(tensor.dtype) || mask?.rank !== 1)
      throw Error(t("1次元の数値配列と真偽値配列を接続してください。",
        "Connect a rank-1 numeric tensor and a rank-1 boolean mask."));
    return { tensor: { ...tensor } };
  }
  if (booleanOps.has(k) || bitwiseOps.has(k)) {
    const types = logicInputs(k).map((_, i) => typeOf(d, n.inputs?.[i], seen));
    if (booleanOps.has(k)) {
      if (types.some(ty => ty !== "bool"))
        throw Error(t("論理演算には真偽値を接続してください。", "Boolean operations require boolean inputs."));
      return "bool";
    }
    const kind = scalarKind(types[0]);
    if (hasBitDirection(k) || k === "bit_extract") {
      if (!numericKinds.includes(kind) || !kind.startsWith("u"))
        throw Error(t("x に符号なし整数を接続してください。", "Connect an unsigned integer to x."));
      if (types.slice(1).some(ty => scalarKind(ty) !== "u64"))
        throw Error(k === "bit_extract" ? t("p と n には u64 が必要です。", "Both p and n require u64.")
          : t("k には u64 が必要です。", "k requires u64."));
      return scalarType(kind);
    }
    if (!numericKinds.includes(kind) || kind.startsWith("f") || types.some(ty => scalarKind(ty) !== kind))
      throw Error(t("ビット演算には同じ型の整数を接続してください。",
        "Bitwise operations require integers of the same width and signedness."));
    return scalarType(kind);
  }
  if (k === "clamp") return promotedType(...[0, 1, 2].map(i => typeOf(d, n.inputs?.[i], seen)));
  if (k === "select") {
    const [condition, a, b] = [0, 1, 2].map(i => typeOf(d, n.inputs?.[i], seen));
    if (condition !== "bool")
      throw Error(t("条件に真偽値を接続してください。", "Connect a boolean condition."));
    if (scalarKind(a) && scalarKind(b)) return promotedType(a, b);
    if (a !== "enum" && (a === b || (a.vector && a.vector === b.vector) ||
        (isSetType(a) && isSetType(b) && a !== "bool_set" && b !== "bool_set" && a.set === b.set) ||
        (a.bit_set && a.bit_set.width === b.bit_set?.width) ||
        (isFixedType(a) && isFixedType(b) && a.fixed.dtype === b.fixed.dtype && a.fixed.fraction_bits === b.fixed.fraction_bits) ||
        (a.complex && a.complex === b.complex) ||
        (a.bool_tensor && a.bool_tensor.rank === b.bool_tensor?.rank) ||
        (a.tensor && a.tensor.dtype === b.tensor?.dtype && a.tensor.rank === b.tensor.rank)))
      return a;
    throw Error(t("列挙型以外の同じ型か、共通型に変換できる数値を接続してください。",
      "Use matching non-enum types or numbers with a common type."));
  }
  if (k === "text_find" || k === "tensor_find") return "index_option";
  if (k === "text_replace" || k === "text_case" || k === "text_trim") return "text";
  if (rankOneOps.has(k)) {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    if (tensor?.rank !== 1 || !numericKinds.includes(tensor.dtype))
      throw Error(t("1次元の数値配列を接続してください。", "Connect a rank-1 numeric tensor."));
    if (k === "tensor_stride" && (scalarKind(typeOf(d, n.inputs?.[1], seen)) !== "i64" ||
        scalarKind(typeOf(d, n.inputs?.[2], seen)) !== "u64"))
      throw Error(t("開始位置に i64、間隔に u64 を接続してください。", "Connect an i64 start and a u64 step."));
    if (k === "tensor_channels") channelCount(v.tensor_channels.count);
    return k === "tensor_extrema" ? scalarType(tensor.dtype) : { tensor: { ...tensor } };
  }
  if (k === "tensor_split") {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    if (tensor?.rank !== 2 || !numericKinds.includes(tensor.dtype))
      throw Error(t("2次元の数値配列を接続してください。", "Connect a rank-2 numeric tensor."));
    return { tensor: { ...tensor } };
  }
  if (k === "tensor_fill") {
    const dtype = scalarKind(typeOf(d, n.inputs?.[0], seen));
    if (!dtype) throw Error(t("数値の初期値を接続してください。", "Connect a numeric scalar as the fill value."));
    return { tensor: { dtype, rank: v.tensor_fill.shape.length } };
  }
  if (k === "reshape") {
    const { vector, tensor } = typeOf(d, n.inputs?.[0], seen);
    const dtype = vector ?? tensor?.dtype;
    if (!dtype) throw Error(t("型付きベクトルか多次元配列を接続してください。",
      "Connect a typed vector or tensor."));
    return { tensor: { dtype, rank: v.reshape.shape.length } };
  }
  if (["tensor_shape", "tensor_count", "transpose", "tensor_reverse", "tensor_replace",
    "tensor_slice", "tensor_insert", "tensor_concat"].includes(k)) {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    if (!tensor) throw Error(t("多次元配列を接続してください。", "Connect a tensor."));
    if (k === "tensor_shape") return { vector: "u64" };
    if (k === "tensor_count") return scalarType("u64");
    if (k === "tensor_slice") {
      const { starts, counts } = v.tensor_slice;
      if (starts.length !== tensor.rank || counts.length !== tensor.rank)
        throw Error(t("各軸に開始位置と個数を指定してください。", "Specify a start and count for each axis."));
      return { tensor: { ...tensor } };
    }
    if (k === "tensor_insert" || k === "tensor_concat") {
      const other = typeOf(d, n.inputs?.[1], seen).tensor;
      if (!other || tensor.dtype !== other.dtype || tensor.rank !== other.rank)
        throw Error(t("2つの配列の要素型と次元数を揃えてください。",
          "Both tensors must have the same element type and rank."));
      if (k === "tensor_insert" && tensor.rank !== 1)
        throw Error(t("挿入には1次元配列が必要です。", "Insertion requires rank-1 tensors."));
      return { tensor: { ...tensor } };
    }
    if (k === "tensor_reverse") return { tensor: { ...tensor } };
    if (k === "tensor_replace") {
      if (v.tensor_replace.indices.length !== tensor.rank)
        throw Error(t("各軸に添字を1つずつ指定してください。", "Specify one index for each axis."));
      if (scalarKind(typeOf(d, n.inputs?.[1], seen)) !== tensor.dtype)
        throw Error(t("置換値の型を配列の要素型に合わせてください。", "Match the replacement to the tensor element type."));
      return { tensor: { ...tensor } };
    }
    if (tensor.rank !== 2) throw Error(t("転置には2次元配列が必要です。",
      "Transpose requires a rank-2 tensor."));
    return { tensor: { dtype: tensor.dtype, rank: 2 } };
  }
  if (k === "nd_index") {
    const { tensor } = typeOf(d, n.inputs?.[0], seen);
    if (!tensor || v.nd_index.indices.length !== tensor.rank)
      throw Error(t("多次元配列の各軸に添字か null を指定してください。",
        "Specify an index or null for each tensor axis."));
    const rank = v.nd_index.indices.filter(index => index === null).length;
    return rank ? { tensor: { dtype: tensor.dtype, rank } } : scalarType(tensor.dtype);
  }
  if (k === "utf8_encode" || k === "byte_slice") return { vector: "u8" };
  if (k === "utf8_decode" || k === "text_slice") return "text";
  if (k === "scalar_count" || k === "utf8_size") return scalarType("u64");
  if (["add", "subtract", "multiply"].includes(k))
    return promotedType(...[0, 1].map(i => typeOf(d, n.inputs?.[i], seen)));
  if (["index", "sum", "append"].includes(k)) {
    const source = typeOf(d, n.inputs?.[0], seen);
    return k === "append" ? source : source.vector ? scalarType(source.vector) : "number";
  }
  if (k === "enum_select") return "enum";
  if (k === "constant" || k === "case" || k === "enum_case") {
    const a = k === "constant" ? v.constant : k === "case" ? v.case.default
      : v.enum_case.default ?? Object.values(v.enum_case.arms)[0];
    if (a?.dtype) return a.values ? { vector: a.dtype } : scalarType(a.dtype);
    return Array.isArray(a)
      ? "array"
      : typeof a === "boolean"
        ? "bool"
        : typeof a === "string"
          ? "text"
          : "number";
  }
  if (k === "display" || k.endsWith("_loop"))
    return typeOf(d, n.inputs?.[k === "for_loop" ? 1 : 0], seen);
  if (k === "port") {
    const source = d.graph.nodes.find(x => x.id === n.inputs?.[0]);
    if (source?.op === "tensor_stack_padded") {
      if (v.port.id !== "valid")
        throw Error(t("有効マスクの出力 ID は valid です。", "Use valid for the validity mask."));
      return { bool_tensor: { rank: typeOf(d, source.id, seen).tensor.rank } };
    }
    if (source?.op.split_timestamp) {
      if (v.port.id !== "nanos")
        throw Error(t("ナノ秒の出力 ID は nanos です。", "Use nanos for the nanoseconds output."));
      typeOf(d, source.id, seen);
      return scalarType("u32");
    }
    if (source?.op === "split_complex") {
      if (v.port.id !== "imaginary")
        throw Error(t("虚部の出力 ID は imaginary です。", "Use imaginary for the imaginary part."));
      return typeOf(d, source.id, seen);
    }
    if (source?.op === "random_uniform") {
      if (v.port.id !== "state")
        throw Error(t("次状態の出力 ID は state です。", "Use state for the next state output."));
      typeOf(d, source.id, seen);
      return "rng_state";
    }
    if (source?.op.div_rem) {
      if (v.port.id !== "remainder")
        throw Error(t("余りの出力 ID は remainder です。", "Use remainder for the remainder output."));
      return typeOf(d, source.id, seen);
    }
    if (source?.op === "tensor_mask") {
      if (v.port.id !== "indices")
        throw Error(t("元の添字の出力 ID は indices です。", "Use indices for the original positions."));
      typeOf(d, source.id, seen);
      return { tensor: { dtype: "u64", rank: 1 } };
    }
    if (source?.op === "text_replace") {
      if (v.port.id !== "count")
        throw Error(t("置換回数の出力 ID は count です。", "Use count for the replacement count."));
      return scalarType("u64");
    }
    if (source?.op.tensor_channels) {
      const count = channelCount(source.op.tensor_channels.count);
      if (!/^ch[1-9][0-9]{0,3}$/.test(v.port.id) || Number(v.port.id.slice(2)) >= count)
        throw Error(t("有効な追加チャネルを選択してください。", "Select an available additional channel."));
      return typeOf(d, source.id, seen);
    }
    if (source?.op === "tensor_extrema") {
      if (!extremaPorts.has(v.port.id))
        throw Error(t("最大最小の追加出力を選択してください。", "Select an extrema output port."));
      const maximum = typeOf(d, source.id, seen);
      return v.port.id === "min" ? maximum : scalarType("u64");
    }
    if (hasRemovedPort(source)) {
      if (v.port.id !== "removed")
        throw Error(t("追加出力 ID は removed を指定してください。", "Use removed as the output port ID."));
      const { tensor } = typeOf(d, source.id, seen);
      return { tensor: { dtype: tensor.dtype, rank: 1 } };
    }
    return typeOf(lookup(source?.op.call), v.port.id, seen);
  }
  if (isBranch(k)) {
    const inputs = (n.inputs || []).map(id => typeOf(d, id, seen));
    const selector = k === "branch" ? "bool" : "text";
    const invalid = () => Error(t("分岐先の入力と出力の型を確認してください。",
      "Check branch inputs and output types."));
    if (inputs[0] !== selector) throw invalid();
    let output;
    for (const target of branchDefinitions(v)) {
      if (!target) throw invalid();
      const args = params(target);
      if (inputs.length !== args.length + 1 ||
          args.some((arg, i) => str(arg.op.param.ty) !== str(inputs[i + 1]))) throw invalid();
      const ty = typeOf(target, target.output, seen);
      if (output !== undefined && str(output) !== str(ty)) throw invalid();
      output = ty;
    }
    return output;
  }
  if (k === "call" || k === "sequence") {
    const sub = lookup(v.call || v.sequence.steps.at(-1));
    return typeOf(sub, sub?.output, seen);
  }
  return ["acquire", "array", "append", "history", "pipeline", "stream_tap", "periodic", "timing_tap"].includes(k)
    ? "array"
    : k === "concat"
      ? "text"
      : "number";
}
function extract() {
  $("menu").hidden = true;
  const inside = nodes().filter((n) => selected.has(n.id)),
    outside = nodes().filter((n) => !selected.has(n.id));
  const crosses = (n, id) => selected.has(n.id) !== selected.has(id);
  if (nodes().some(n => n.inputs?.some(id =>
      op(n) === "enum_case" && crosses(n, id))))
    return fail(t(
      "列挙の配線を分割できません。列挙選択と分岐を一緒に選択してください。",
      "Keep enum wires together. Select the Enum selector and all of its Enum cases.",
    ));
  if (nodes().some(n => op(n) === "timing_tap" && crosses(n, n.inputs?.[0])))
    return fail(t(
      "周期実行ノードと接続されたすべての時間モニターを一緒に選択してください。",
      "Select the Periodic loop node and all connected timing monitors together.",
    ));
  if (nodes().some(n => op(n) === "stream_tap" && crosses(n, n.inputs?.[0])))
    return fail(t(
      "生産者・消費者ノードと接続されたすべてのモニターを一緒に選択してください。",
      "Select the Producer–Consumer node and all its connected monitors together.",
    ));
  if (
    !inside.length ||
    inside.some((n) => ["display", "param", "acquire"].includes(op(n))) ||
    nodes().some(
      (n) =>
        n.after?.some((x) => crosses(n, x)) ||
        (["port", "history", "iterations", "collect"].includes(op(n)) && crosses(n, n.inputs?.[0])),
    )
  )
    return fail(
      t(
        "表示・引数・模擬収録は外に残し、順序線・追加出力・履歴・完了回数・条件付き収集の接続を分割しないでください。",
        "Keep Display, parameters and Virtual DAQ outside. Keep order, port, history, iteration count and collection links together.",
      ),
    );
  // A path that exits and re-enters the selection would make the call depend on itself.
  const downstream = new Set(selected);
  for (let i = 0; i < outside.length; i++) {
    const size = downstream.size;
    for (const n of outside)
      if (
        [...(n.inputs || []), ...(n.after || [])].some((id) =>
          downstream.has(id),
        )
      )
        downstream.add(n.id);
    if (size === downstream.size) break;
  }
  if (
    inside.some((n) =>
      n.inputs?.some((id) => !selected.has(id) && downstream.has(id)),
    )
  )
    return fail(
      t("途中のノードも選択してください", "Include intermediate nodes"),
    );
  const id = prompt(t("部品名", "Subgraph name"), uid("part", defs()));
  if (!id) return;
  if (defs().some((d) => d.id === id))
    return fail(t("名前が重複しています", "Duplicate name"));
  change(() => {
    const m = positions(),
      body = clone(inside),
      inputs = [],
      mapping = new Map();
    for (const n of body.slice())
      n.inputs = (n.inputs || []).map((src) => {
        if (selected.has(src)) return src;
        if (!mapping.has(src)) {
          const ty = typeOf(current(), src);
          if (ty === "timestamp")
            throw Error(t("時刻は引数にできません。時刻の生成元も選択してください。",
              "Timestamps cannot be parameters. Include the source of the timestamp in the selection."));
          if (isSetType(ty))
            throw Error(t("集合は引数にできません。集合の生成元も選択してください。",
              "Sets cannot be parameters. Include the source of the set in the selection."));
          if (ty === "bytes")
            throw Error(t("バイト列 (Bytes) は引数にできません。生成元も選択してください。",
              "Bytes cannot be parameters. Include the source of the byte sequence in the selection."));
          if (ty === "path")
            throw Error(t("パスは引数にできません。パスノードも選択してください。",
              "Paths cannot be parameters. Include the Path node in the selection."));
          if (ty.bit_set)
            throw Error(t("ビット集合は引数にできません。ビット集合ノードも選択してください。",
              "Bit sets cannot be parameters. Include the Bit set node in the selection."));
          if (isFixedType(ty))
            throw Error(t("固定小数点数は引数にできません。固定小数点ノードも選択してください。",
              "Fixed-point values cannot be parameters. Include the Fixed point node in the selection."));
          if (ty.complex)
            throw Error(t("複素数は引数にできません。複素数の生成元も選択してください。",
              "Complex numbers cannot be parameters. Include the source of the complex number in the selection."));
          if (ty === "rng_state")
            throw Error(t("乱数状態は引数にできません。状態の生成元も選択してください。",
              "RNG states cannot be parameters. Include the source of the state in the selection."));
          if (ty.bool_tensor)
            throw Error(t("真偽値配列は引数にできません。配列の生成元も選択してください。",
              "Boolean tensors cannot be parameters. Include the source of the boolean tensor in the selection."));
          if (ty === "index_option")
            throw Error(t("検索結果は引数に指定できません。検索ノードも一緒に選択してください。",
              "Search results cannot be parameters. Include the search node in the selection."));
          if (ty === "enum") throw Error(t("列挙値は引数に指定できません。", "Enum arguments are unsupported."));
          const arg = uid("arg", body);
          body.push({
            id: arg,
            label: src,
            op: { param: { index: inputs.length, ty } },
          });
          mapping.set(src, arg);
          inputs.push(src);
        }
        return mapping.get(src);
      });
    const used = new Set([
      ...outside.flatMap((n) => n.inputs || []),
      current().output,
      current().stop,
      ...(current().exports || []),
    ]);
    const outputs = inside.filter((n) => used.has(n.id)).map((n) => n.id);
    if (!outputs.length) outputs.push(inside.at(-1).id);
    const [output, ...exports] = outputs,
      d = { id, version: 1, output, exports, graph: { nodes: body } };
    // Reuse public producer IDs so external wires and enclosing exports stay stable.
    outside.push({ id: output, op: { call: ref(d) }, inputs });
    for (const extra of exports)
      outside.push({
        id: extra,
        op: { port: { id: extra } },
        inputs: [output],
      });
    current().graph.nodes = outside;
    defs().push(d);
    const key = str(ref(d));
    if (copyWireRoutes(inside, key, new Map(inside.map(n => [n.id, n.id])))) {
      project.layout.onm3 = {
        ...project.layout.onm3,
        [key]: Object.fromEntries(inside.map(n => [n.id, m.get(n.id)])),
      };
    }
    for (const n of inside) if (!outputs.includes(n.id)) m.delete(n.id);
    storePositions(m);
    selected = new Set([output]);
  });
}
function remove() {
  change(() => {
    const d = current();
    if (scope && d.stop && selected.has(d.stop)) {
      checkStopChange(d, null);
      // Keep early exit enabled so its terminal remains available for rewiring.
      d.stop = null;
    }
    const saved = project.layout.onm3?.[layoutKey()];
    if (saved && typeof saved === "object")
      for (const id of selected) delete saved[id];
    current().graph.nodes = nodes().filter((n) => !selected.has(n.id));
    for (const n of nodes()) {
      disconnectInputs(n, source => selected.has(source));
      n.after = n.after?.filter((x) => !selected.has(x));
    }
    selected.clear();
  });
}
const panel = $("panel");
function field(label, value, large = false, parent = panel) {
  if (label) el(parent, "label", label);
  const f = el(parent, large ? "textarea" : "input");
  f.value = Object.is(value, -0) ? "-0.0" : value;
  if (large) f.rows = 6;
  return f;
}
function parse(s) {
  return JSON.parse(s, (_, v) => {
    if (typeof v === "number" && !Number.isFinite(v))
      throw Error(t("数値範囲外", "Number out of range"));
    return v;
  });
}
// Keep decimal strings intact through editing, including leading zeros and -0.
function tensorAxes(k, raw, counts = false) {
  const unsigned = counts || k === "reshape" || k === "tensor_fill" || k === "bool_tensor";
  const nullable = counts || k === "nd_index";
  let axes;
  try { axes = JSON.parse(raw); } catch { /* Show the expected format below. */ }
  if (!Array.isArray(axes) || !axes.length)
    throw Error(t("1軸以上の JSON 配列を入力してください。", "Enter a JSON array with at least one axis."));
  const pattern = unsigned ? /^[0-9]+$/ : /^-?[0-9]+$/;
  for (const [axis, value] of axes.entries()) {
    if (nullable && value === null) continue;
    if (typeof value !== "string" || !pattern.test(value))
      throw Error(t("軸 ", "Axis ") + axis + " · " +
        (counts ? t("u64 の十進文字列か null を指定してください。", "Expected a decimal u64 string or null.")
          : unsigned ? t("u64 の十進文字列を指定してください。", "Expected a decimal u64 string.")
          : k === "nd_index" ? t("i64 の十進文字列か null を指定してください。", "Expected a decimal i64 string or null.")
            : t("i64 の十進文字列を指定してください。", "Expected a decimal i64 string.")));
    // Check the significant digits; do not round through a JS Number.
    numericLiteral(unsigned ? "u64" : "i64", value.replace(/^(-?)0+(?=[0-9])/, "$1"));
  }
  return axes;
}

function bitDirectionForm(k, config) {
  const label = el(panel, "label", t("方向", "Direction"));
  const direction = el(panel, "select");
  label.htmlFor = direction.id = "bitDirection";
  direction.add(new Option(t("左", "Left"), "left"));
  direction.add(new Option(t("右", "Right"), "right"));
  direction.value = config.direction;
  return () => {
    if (!["left", "right"].includes(direction.value))
      throw Error(t("方向を選択してください。", "Choose a direction."));
    return { [k]: { ...config, direction: direction.value } };
  };
}

const supportedRng = config => config.method === "splitmix64" && config.version === 1;
const rngIdentity = config => t("方式 ", "Method ") + str(config.method) + t(" · 版 ", " · Version ") + str(config.version);

// Keep the decimal digits intact. The state can exceed the exact integer range of Number.
function rngStateValue(config, state) {
  if (!supportedRng(config))
    throw Error(t("RNG_STATE · 未対応の乱数状態です。ノードの設定で置き換えてください。",
      "RNG_STATE · Unsupported RNG state. Replace it in the node settings."));
  if (typeof state !== "string" ||
      !/^(0|[1-9][0-9]{0,19})$/.test(state) || BigInt(state) > 18446744073709551615n)
    throw Error(t("RNG_STATE · SplitMix64 v1 の状態は先頭に余分な 0 のない u64 十進文字列で指定してください。",
      "RNG_STATE · SplitMix64 v1 requires a decimal u64 string without leading zeros."));
  return state;
}

function rngStateForm(config) {
  el(panel, "p", rngIdentity(config)).id = "rngStateIdentity";
  let replace;
  if (!supportedRng(config)) {
    el(panel, "small", t(
      "RNG_STATE · この方式または版には未対応です。置き換えると元の乱数列は再現できません。",
      "RNG_STATE · Unsupported method or version. Replacing the state will not reproduce the original sequence."));
    const row = el(panel, "div", undefined, "row");
    replace = el(row, "input");
    replace.type = "checkbox";
    replace.id = "rngStateReplace";
    el(row, "label", t("適用時に状態全体を下記の値で SplitMix64 v1 に置き換える",
      "On Apply, replace the entire state with SplitMix64 v1 using the value below")).htmlFor = replace.id;
  }
  const label = t("再開する状態 (u64 十進文字列)", "Resume state (decimal u64 string)");
  const input = field(label, config.state);
  input.id = "rngStateValue";
  input.inputMode = "numeric";
  input.setAttribute("aria-label", label);
  el(panel, "small", t(
    "SplitMix64 v1 の state を貼り付けて一様乱数に接続します。範囲は 0～18446744073709551615 です。",
    "Paste the SplitMix64 v1 state and connect this node to Uniform random. Range: 0 to 18446744073709551615."));
  return () => {
    const target = replace?.checked ? { method: "splitmix64", version: 1 } : config;
    return { rng_state: { ...target, state: rngStateValue(target, input.value) } };
  };
}

function bitSetForm(config) {
  const label = t("ビット幅 (1～1000000)", "Bit width (1–1,000,000)");
  const input = field(label, config.width);
  input.id = "bitSetWidth";
  input.inputMode = "numeric";
  input.setAttribute("aria-label", label);
  el(panel, "small", t(
    "右端の最下位ビットが位置 0 です。位置は幅未満とし、重複は無視します。幅 4 で [0,2,2] は 0101 です。64 ビットを超えると両端の 32 ビットずつを表示します。",
    "Position 0 is the rightmost, least significant bit. Positions must be below the width. Duplicates are ignored. At width 4, [0,2,2] gives 0101. Above 64 bits, only the first and last 32 bits are shown."));
  return () => {
    const width = bitSetWidth(/^[0-9]+$/.test(input.value) ? Number(input.value) : NaN);
    return { bit_set: { ...config, width } };
  };
}

function fixedPointForm(n) {
  const label = t("小数部ビット数 f", "Fractional bits f");
  const input = field(label, n.op.fixed_point.fraction_bits);
  input.id = "fixedFractionBits";
  input.inputMode = "numeric";
  input.setAttribute("aria-label", label);
  el(panel, "small", t(
    "原値 × 2^(−f) を正確な十進数で表示します。f は 0 以上、原値の整数型のビット幅未満です。例 · i8 の −5 と f=2 で −1.25。",
    "Displays raw × 2^(−f) as an exact decimal. Use 0 ≤ f < the integer width in bits. For example, i8 −5 with f=2 gives −1.25."));
  return () => {
    const bits = /^[0-9]+$/.test(input.value) ? Number(input.value) : NaN;
    if (n.inputs?.[0]) fixedType(typeOf(current(), n.inputs[0]), bits);
    else checkFractionBits(bits, 64);
    return { fixed_point: { ...n.op.fixed_point, fraction_bits: bits } };
  };
}

function inverseTrigForm(config) {
  const label = el(panel, "label", t("逆三角関数の種類", "Inverse function"));
  const pick = el(panel, "select");
  label.htmlFor = pick.id = "inverseTrigFunction";
  pick.add(new Option(t("asin · 逆正弦", "asin · Arcsine"), "asin"));
  pick.add(new Option(t("acos · 逆余弦", "acos · Arccosine"), "acos"));
  pick.add(new Option(t("atan · 逆正接", "atan · Arctangent"), "atan"));
  pick.value = config.function;
  el(panel, "small", t(
    "主値をラジアンで返します。asin と acos の入力範囲は −1 以上 1 以下です。",
    "Returns the principal angle in radians. The input for asin and acos must be in [−1, 1]."));
  return () => {
    if (!["asin", "acos", "atan"].includes(pick.value))
      throw Error(t("逆三角関数を選択してください。", "Choose an inverse trigonometric function."));
    return { inverse_trig: { ...config, function: pick.value } };
  };
}

function divRemForm(config) {
  const label = el(panel, "label", t("商の丸め方向", "Quotient rounding"));
  const pick = el(panel, "select");
  label.htmlFor = pick.id = "divRemRounding";
  pick.add(new Option(t("ゼロ方向", "Toward zero"), "toward_zero"));
  pick.add(new Option(t("負の無限大方向", "Floor"), "floor"));
  pick.value = config.rounding ?? "toward_zero";
  el(panel, "small", t(
    "主出力は商です。余りは追加出力端子 remainder で取得します。−7 ÷ 3 の商と余りは、ゼロ方向で (−2, −1)、負の無限大方向で (−3, 2) です。",
    "The main output is the quotient. Connect an Output port with ID remainder for the remainder. For −7 ÷ 3, rounding toward zero gives (−2, −1) and floor gives (−3, 2)."));
  return () => {
    if (!["toward_zero", "floor"].includes(pick.value))
      throw Error(t("商の丸め方向を指定してください。", "Choose how to round the quotient."));
    return { div_rem: { ...config, rounding: pick.value } };
  };
}

function collectBody(d, n) {
  if (n.inputs?.length !== 1) return;
  const source = d.graph.nodes.find(child => child.id === n.inputs[0]);
  if (source?.op.for_loop) return lookup(source.op.for_loop.body);
}

function collectedType(ty) {
  if (ty === "bool") return { bool_tensor: { rank: 1 } };
  if (ty === "number") return "array";
  if (!ty || !Object.hasOwn(ty, "scalar") || !numericKinds.includes(ty.scalar)) return null;
  return ty.scalar === "f64" ? "array" : { vector: ty.scalar };
}

function checkCollect(body, config, seen = new Map()) {
  if (!body)
    throw Error(t("For ループの出力に直接接続してください。", "Connect directly to a For loop output."));
  const { value, accept } = config;
  const output = value != null && (!value || !body.exports?.includes(value))
    ? null : collectedType(typeOf(body, value ?? body.output, seen));
  if (!output)
    throw Error(t("主出力または追加出力から数値か真偽値を選んでください。",
      "Choose a number or boolean from the main output or exports."));
  if (!accept || !body.exports?.includes(accept) || typeOf(body, accept, seen) !== "bool")
    throw Error(t("収集条件には公開された真偽値を選んでください。",
      "Choose an exported boolean for the collection condition."));
  return output;
}

function collectForm(n) {
  const body = collectBody(current(), n);
  const config = n.op.collect;
  const seen = new Map();
  function picker(id, caption, matches, saved, first) {
    function available(key) {
      try { return matches(typeOf(body, key, seen)); }
      catch { return false; } // A broken draft export must not block other choices.
    }
    const label = el(panel, "label", caption);
    const pick = el(panel, "select");
    label.htmlFor = pick.id = id;
    pick.style.width = "100%";
    pick.add(new Option(first, ""));
    if (id === "collectValue" && body && !available(body.output))
      pick.options[0].disabled = true;
    const ids = new Set(body?.exports || []);
    for (const key of ids)
      if (key && available(key)) pick.add(new Option(key, key));
    if (saved && (!ids.has(saved) || !available(saved)))
      pick.add(new Option(t("未解決 · ", "Unresolved · ") + saved, saved));
    pick.value = saved ?? "";
    return pick;
  }
  const value = picker("collectValue", t("収集する値", "Value to collect"), collectedType, config.value,
    t("主出力", "Main output") + (body ? " · " + body.output : ""));
  // A stored empty ID is invalid. Only an omitted value selects the main output.
  let unresolved;
  if (config.value === "") {
    const reserved = new Set([...(body?.exports || []), ...(body?.graph.nodes || []).map(child => child.id)]);
    let i = 0;
    do { unresolved = "__empty_output_" + i++; } while (reserved.has(unresolved));
    value.add(new Option(t("未解決 · 空の ID", "Unresolved · empty ID"), unresolved));
    value.value = unresolved;
  }
  const accept = picker("collectAccept", t("収集条件 (真偽値)", "Accept if true"), ty => ty === "bool", config.accept,
    t("条件を選択", "Choose a condition"));
  el(panel, "small", t(
    "For ループに直接つなぎます。条件が真の反復だけを順に集めます。f64 は数値配列、整数と f32 は同じ型のベクトル、真偽値は1次元の真偽値配列になります。追加の値と条件は、ループ本体の追加出力 ID で公開してください。",
    "Connect directly to a For loop. Accepted values keep iteration order. f64 produces a number array. Integers and f32 produce a vector of the same type. Booleans produce a rank-1 boolean tensor. Publish the condition and any extra value using the loop body's Exports field."));
  return () => {
    if (value.value === unresolved)
      throw Error(t("COLLECT · 主出力または追加出力から数値か真偽値を選び直してください。",
        "COLLECT · Select a numeric or boolean main output or export."));
    const updated = { ...config, accept: accept.value };
    if (value.value) updated.value = value.value;
    else delete updated.value;
    checkCollect(collectBody(current(), n), updated);
    return { collect: updated };
  };
}

function tripCountForm(config) {
  const label = el(panel, "label");
  const shortest = el(label, "input");
  shortest.id = "tripShortest";
  shortest.type = "checkbox";
  shortest.style.width = "auto";
  shortest.checked = config.shortest === true;
  label.append(t("最短の配列に合わせる", "Use the shortest array"));
  el(panel, "small", t(
    "数値配列を2つ以上つなぎ、反復回数 N を求めます。通常は配列の長さが異なるとエラーになります。チェックすると最短の長さを返し、それより後の要素は反復の対象外になります。",
    "Connect at least two number arrays to get the iteration count N. Unequal lengths cause an error by default. Select this option to return the shortest length and skip the remaining elements during iteration."));
  return () => ({ array_trip_count: { ...config, shortest: shortest.checked } });
}

function rangeForm(config) {
  function endpoint(id, text, checked) {
    const label = el(panel, "label");
    const input = el(label, "input");
    input.id = id;
    input.type = "checkbox";
    input.style.width = "auto";
    input.checked = checked ?? true;
    label.append(text);
    return input;
  }
  const lower = endpoint("includeLower", t("下限を含む", "Include lower bound"), config.include_lower);
  const upper = endpoint("includeUpper", t("上限を含む", "Include upper bound"), config.include_upper);
  el(panel, "small", t("上下限が同じときは、両端を含めた場合だけその値を範囲内とします。",
    "If the bounds are equal, that value is in range only when both endpoints are included."));
  return () => ({ in_range: { ...config, include_lower: lower.checked, include_upper: upper.checked } });
}

function timestampForm(k, config) {
  const label = el(panel, "label", k === "timestamp"
    ? t("入力秒の基準", "Input epoch") : t("出力秒の基準", "Output epoch"));
  const pick = el(panel, "select");
  label.htmlFor = pick.id = "timestampEpoch";
  for (const [id, name] of timestampEpochs) pick.add(new Option(name, id));
  pick.value = config.epoch;
  el(panel, "small", k === "timestamp"
    ? t("時刻は Unix 秒と 0～999999999 ナノ秒で保持します。基準の 0.5 秒前は −1 秒と 500000000 ナノ秒です。",
        "Stores Unix seconds and 0–999999999 nanoseconds. For half a second before the epoch, use −1 second and 500000000 nanoseconds.")
    : t("主出力は選んだ基準からの秒 (i64) です。追加出力 nanos で秒未満のナノ秒 (u32) を取得します。",
        "The main output is i64 seconds since the chosen epoch. Use the nanos output for the u32 subsecond nanoseconds."));
  return () => {
    if (!timestampEpochs.has(pick.value))
      throw Error(t("時刻の基準を選択してください。", "Select a timestamp epoch."));
    return { [k]: { ...config, epoch: pick.value } };
  };
}

function pathForm(config) {
  const label = el(panel, "label", t("パスの書式", "Path style"));
  const pick = el(panel, "select");
  label.htmlFor = pick.id = "pathStyle";
  for (const [style, name] of pathStyles) pick.add(new Option(name, style));
  pick.value = config.style;
  el(panel, "small", t(
    "指定の書式で絶対パスと相対パスを判定します。.. を含め元の表記を保持し、ファイルにはアクセスしません。空文字列と NUL を含む文字列は PATH_INVALID になります。",
    "Classifies the path as absolute or relative using the selected style. Keeps the original text, including .., without accessing files. Empty text or a NUL character gives PATH_INVALID."));
  return () => {
    if (!pathStyles.has(pick.value))
      throw Error(t("パスの書式を選択してください。", "Select a path style."));
    return { path: { ...config, style: pick.value } };
  };
}

function textTransformForm(k, config) {
  const changeCase = k === "text_case";
  const key = changeCase ? "direction" : "edge";
  const choices = changeCase ? caseDirections : trimEdges;
  const label = el(panel, "label", changeCase ? t("変換方向", "Case") : t("空白を除く位置", "Trim whitespace from"));
  const pick = el(panel, "select");
  label.htmlFor = pick.id = changeCase ? "textCaseDirection" : "textTrimEdge";
  for (const [id, names] of Object.entries(choices)) pick.add(new Option(t(...names), id));
  pick.value = config[key];
  el(panel, "small", changeCase
    ? t("言語設定によらず Unicode の規則で変換します。変換後の長さが上限を超えると LIMIT になります。",
        "Uses Unicode case mapping regardless of language. Results exceeding the output limit give LIMIT.")
    : t("指定した端から Unicode の空白文字を取り除きます。途中の空白は保持します。",
        "Removes Unicode whitespace at the selected ends and preserves interior whitespace."));
  return () => {
    if (!Object.hasOwn(choices, pick.value)) throw Error(t("設定を選択してください。", "Select an option."));
    return { [k]: { ...config, [key]: pick.value } };
  };
}

function channelCount(text) {
  if (typeof text !== "string" || !/^[1-9][0-9]{0,3}$/.test(text) || Number(text) > 1024)
    throw Error("CHANNEL_COUNT · " + t("先頭に 0 を付けず 1～1024 の整数を入力してください。",
      "Enter an integer from 1 to 1024 without leading zeros."));
  return Number(text);
}

function channelPortForm(port, source) {
  // Invalid draft counts must never allocate a large option list or prevent editing.
  let count = 0;
  try { count = channelCount(source.count); } catch { /* Prompt for a correction below. */ }
  const choices = new Map();
  for (let i = 1; i < count; i++) choices.set("ch" + i, ["チャネル " + i, "Channel " + i]);
  const help = count > 1 ? t("ch0 は主出力です。", "Use the main output for ch0.")
    : t("追加出力にはチャネル数を 2～1024 に設定してください。",
      "Set the source channel count to 2–1024 to use an additional output.");
  return outputPortPicker(port, choices, help,
    t("有効な追加チャネルを選択してください。", "Select an available additional channel."));
}

function extremaPortForm(port) {
  return outputPortPicker(port, extremaPorts,
    t("位置は 0 起点の u64 です。同値のときは最初の位置を返します。",
      "Indices are zero-based u64 values. Ties use the first occurrence."),
    t("最大最小の追加出力を選択してください。", "Select an extrema output port."));
}

function outputPortPicker(port, choices, help, error, fieldId = "tensorPortId") {
  const label = el(panel, "label", t("追加出力", "Output port"));
  const pick = el(panel, "select");
  label.htmlFor = pick.id = fieldId;
  for (const [id, names] of choices)
    pick.add(new Option(t(...names) + " · " + id, id));
  if (!choices.has(port.id))
    pick.add(new Option(t("未解決", "Unresolved") + " · " + port.id, port.id));
  pick.value = port.id;
  el(panel, "small", help);
  return () => {
    if (!choices.has(pick.value)) throw Error(error);
    return { port: { ...port, id: pick.value } };
  };
}

function tensorIntegerField(id, label, value, dtype) {
  const f = field(label, value);
  f.id = id;
  f.setAttribute("aria-label", label);
  return () => {
    const pattern = dtype === "u64" ? /^[0-9]+$/ : /^-?[0-9]+$/;
    if (!pattern.test(f.value))
      throw Error(label + " · " + t("十進整数を指定してください。", "Enter a decimal integer."));
    numericLiteral(dtype, f.value.replace(/^(-?)0+(?=[0-9])/, "$1"));
    return f.value;
  };
}

function booleanTensorValues(shape, raw) {
  // Keep the product bounded. A later zero axis still makes the final size zero.
  let size = 1n;
  const overflow = 1n << 64n;
  for (const axis of shape) {
    size *= BigInt(axis);
    if (size >= overflow) size = overflow;
  }
  if (size === overflow)
    throw Error(t("SHAPE · 要素数が u64 の範囲を超えています。", "SHAPE · Element count exceeds u64."));
  if (size > 1000000n || raw.length > 8388608)
    throw Error(t("LIMIT · 最大100万要素、入力は 8 MiB までです。", "LIMIT · Up to 1,000,000 elements and 8 MiB of input."));
  let values;
  try { values = JSON.parse(raw); } catch { /* Explain the required format below. */ }
  if (!Array.isArray(values) || !values.every(v => typeof v === "boolean"))
    throw Error(t("true と false の配列を入力してください。", "Enter an array of true and false values."));
  if (values.length > 1000000)
    throw Error(t("LIMIT · 最大100万要素です。", "LIMIT · Up to 1,000,000 elements."));
  if (BigInt(values.length) !== size)
    throw Error(t("SHAPE · 形状に必要な要素数は " + size + "、入力は " + values.length + " です。",
      "SHAPE · The shape requires " + size + " elements. Received " + values.length + "."));
  return values;
}

function booleanTensorForm(config) {
  const shape = field(t("各軸の長さ (JSON)", "Axis lengths (JSON)"), str(config.shape), true);
  shape.previousElementSibling.htmlFor = shape.id = "boolTensorShape";
  shape.rows = 2;
  const values = field(t("真偽値の配列 (JSON)", "Boolean values (JSON)"), str(config.values), true);
  values.previousElementSibling.htmlFor = values.id = "boolTensorValues";
  values.spellcheck = shape.spellcheck = false;
  el(panel, "small", t('軸の長さは十進文字列です。例 ["2","2"] では [true,true,true,false] のように最終軸から順に並べます。空配列は ["0"] と [] です。',
    'Use decimal strings for lengths. For ["2","2"], enter a flat list such as [true,true,true,false] with the last axis varying fastest. Use ["0"] and [] for an empty tensor.'));
  return () => {
    if (shape.value.length + values.value.length > 8388608) throw Error("LIMIT · 8 MiB");
    const axes = tensorAxes("bool_tensor", shape.value);
    return { bool_tensor: { ...config, shape: axes, values: booleanTensorValues(axes, values.value) } };
  };
}

function tensorForm(k, config) {
  if (k === "tensor_channels") {
    const label = t("チャネル数 (1～1024)", "Channels (1–1024)");
    const f = field(label, config.count);
    f.id = "tensorChannelCount";
    f.setAttribute("aria-label", label);
    f.inputMode = "numeric";
    el(panel, "small", t(
      "入力の先頭から各チャネルへ順番に振り分けます。主出力は ch0 です。ch1 以降は追加出力端子を直接つないで選択します。空のチャネルも保持します。",
      "Distributes elements across channels in turn, preserving empty channels. The main output is ch0. Connect an Output port directly to select ch1 or higher."));
    return () => {
      channelCount(f.value);
      return { tensor_channels: { ...config, count: f.value } };
    };
  }
  if (k === "tensor_delete") {
    const start = tensorIntegerField("tensorDeleteStart", t("開始位置 (0 起点)", "Start (zero-based)"), config.start, "i64");
    const count = tensorIntegerField("tensorDeleteCount", t("削除個数", "Count to remove"), config.count, "u64");
    return () => ({ tensor_delete: { ...config, start: start(), count: count() } });
  }
  if (k === "tensor_split") {
    const label = el(panel, "label", t("取り出す方向", "Extract a row or column"));
    const direction = el(panel, "select");
    label.htmlFor = direction.id = "tensorSplitDirection";
    direction.add(new Option(t("行", "Row"), "row"));
    direction.add(new Option(t("列", "Column"), "column"));
    direction.value = config.direction;
    const position = tensorIntegerField("tensorSplitPosition", t("位置 (0 起点)", "Position (zero-based)"), config.position, "i64");
    return () => ({ tensor_split: { ...config, direction: direction.value, position: position() } });
  }
  if (k === "tensor_sort") {
    const label = el(panel, "label", t("並べ替えの順序", "Sort order"));
    const order = el(panel, "select");
    label.htmlFor = order.id = "tensorSortOrder";
    order.add(new Option(t("昇順", "Ascending"), "ascending"));
    order.add(new Option(t("降順", "Descending"), "descending"));
    order.value = config.order;
    el(panel, "small", t("同じ値の要素は元の順序を保ちます。", "Equal elements retain their original order."));
    return () => ({ tensor_sort: { ...config, order: order.value } });
  }
  if (k === "tensor_slice") {
    function axisField(label, id, values) {
      const f = field(label, str(values), true);
      f.id = id;
      f.rows = 2;
      f.spellcheck = false;
      f.setAttribute("aria-label", label);
      return f;
    }
    const startField = axisField(t("開始位置 (JSON)", "Start positions (JSON)"), "tensorSliceStarts", config.starts);
    const countField = axisField(t("取得個数 (JSON)", "Counts (JSON)"), "tensorSliceCounts", config.counts);
    el(panel, "small", t('各軸の開始位置は 0 起点の i64 文字列です。個数は u64 文字列で、null は末尾までを表します。例 ["2",null]。',
      'Use zero-based i64 strings for starts and u64 strings for counts. Use null to read to the end, e.g. ["2",null].'));
    return () => {
      const starts = tensorAxes(k, startField.value);
      const counts = tensorAxes(k, countField.value, true);
      if (starts.length !== counts.length)
        throw Error(t("開始位置と個数の軸数を揃えてください。", "Starts and counts must cover the same number of axes."));
      return { tensor_slice: { ...config, starts, counts } };
    };
  }
  if (["tensor_reverse", "tensor_concat", "tensor_insert", "tensor_rotate"].includes(k)) {
    const rotate = k === "tensor_rotate";
    const insert = k === "tensor_insert";
    const key = rotate ? "shift" : insert ? "position" : "axis";
    const label = rotate ? t("移動量 (i64)", "Shift (i64)")
      : insert ? t("挿入位置 (0 起点)", "Insertion position (zero-based)")
      : k === "tensor_concat" ? t("連結する軸 (0 起点)", "Axis to concatenate (zero-based)")
        : t("反転する軸 (0 起点)", "Axis to reverse (zero-based)");
    const f = field(label, config[key]);
    f.id = { tensor_insert: "tensorInsertPosition", tensor_concat: "tensorConcatAxis",
      tensor_reverse: "tensorReverseAxis", tensor_rotate: "tensorRotateShift" }[k];
    f.setAttribute("aria-label", label);
    if (rotate)
      el(panel, "small", t("正の数で右へ、負の数で左へ循環移動します。例 [1,2,3] を -1 移動すると [2,3,1] です。",
        "Positive shifts rotate right and negative shifts rotate left. Shifting [1,2,3] by -1 gives [2,3,1]."));
    else if (insert)
      el(panel, "small", t("1次元配列の指定位置の直前に挿入します。配列の長さを指定すると末尾に追加します。",
        "Insert before this position in a rank-1 tensor. Use its length to append."));
    else if (k === "tensor_concat")
      el(panel, "small", t("第1入力の後に第2入力を連結します。指定した軸以外の長さを揃えてください。",
        "Join the second tensor after the first. Lengths must match on all other axes."));
    else
      el(panel, "small", t("2次元配列では 0 で行の順、1 で列の順を反転します。",
        "For a matrix, 0 reverses the order of rows and 1 reverses the order of columns."));
    return () => {
      if (!/^-?[0-9]+$/.test(f.value))
        throw Error(rotate ? t("移動量を整数で指定してください。", "Enter an integer shift.")
          : insert ? t("挿入位置を整数で指定してください。", "Enter an integer position.")
          : t("軸を整数で指定してください。", "Enter an integer axis."));
      numericLiteral("i64", f.value.replace(/^(-?)0+(?=[0-9])/, "$1"));
      return { [k]: { ...config, [key]: f.value } };
    };
  }
  const shape = k === "reshape" || k === "tensor_fill";
  const key = shape ? "shape" : "indices";
  const label = shape ? t("各軸の長さ (JSON)", "Axis lengths (JSON)") : t("各軸の添字 (JSON)", "Axis indices (JSON)");
  const f = field(label, str(config[key]), true);
  f.id = { reshape: "reshapeShape", nd_index: "ndIndices", tensor_fill: "tensorFillShape",
    tensor_replace: "tensorReplaceIndices" }[k];
  f.setAttribute("aria-label", label);
  f.rows = 3;
  f.spellcheck = false;
  if (k === "tensor_fill")
    el(panel, "small", t('全要素に同じ初期値を使います。軸の長さは u64 の文字列です。例 ["2","3"]。',
      'Fill all elements with the same value. Enter lengths as u64 strings, e.g. ["2","3"].'));
  else if (k === "tensor_replace")
    el(panel, "small", t('各軸に 0 起点の i64 文字列を指定します。例 ["1","0"]。置換値は要素と同じ型にします。',
      'Use a zero-based i64 string per axis, e.g. ["1","0"]. Match the replacement to the element type.'));
  else el(panel, "small", shape
    ? t('型付きベクトルか多次元配列を接続します。長さは u64 の文字列です。例 ["2","2"]。要素数を保ち、末尾の軸が最速で変化します。',
        'Connect a typed vector or tensor. Use u64 strings, e.g. ["2","2"]. Keep the same element count. The last axis varies fastest.')
    : t('0 起点の i64 文字列で指定し、残す軸には null を使います。例 ["1",null]。',
        'Use zero-based i64 strings and null to keep an axis, e.g. ["1",null].'));
  return () => ({ [k]: { ...config, [key]: tensorAxes(k, f.value) } });
}

function tapFields() {
  return {
    latest: t("最新値", "Latest values"),
    versions: t("通知の版番号", "Notification versions"),
    depth: t("キュー残数", "Queue depth"),
    wait_ms: t("送信待ち時間 (ms)", "Send wait (ms)"),
  };
}
function timingFields() {
  return {
    intervals: t("開始間隔 (µs)", "Start intervals (µs)"),
    jitter: t("ジッター (µs)", "Signed jitter (µs)"),
    max_jitter: t("最大絶対偏差 (µs)", "Max absolute jitter (µs)"),
    overrun: t("期限超過時間 (µs)", "Overrun (µs)"),
    skipped: t("飛ばした周期数", "Skipped periods"),
  };
}
function waitModes() {
  return {
    boundary: t("周期境界待機", "Boundary wait"),
    relative: t("相対待機", "Relative wait"),
  };
}
function choiceField(id, caption, labels, selected) {
  const label = el(panel, "label", caption);
  const pick = el(panel, "select");
  label.htmlFor = pick.id = id;
  for (const [key, value] of Object.entries(labels)) pick.add(new Option(value, key));
  pick.value = selected;
  return pick;
}
function tapForm(k, spec) {
  const timing = k === "timing_tap";
  const pick = choiceField(
    timing ? "timingField" : "tapField",
    t("観測項目", "Monitor output"),
    timing ? timingFields() : tapFields(),
    spec.field,
  );
  pick.title = timing
    ? t("周期実行ノードの出力に直接接続します。", "Wire directly to a Periodic loop output.")
    : t("生産者・消費者ノードの出力に直接接続します。", "Wire directly to a Producer–Consumer output.");
  el(panel, "small", pick.title);
  if (timing) el(panel, "small", t(
    "ジッターは開始間隔から設定周期を引いた値です。開始が2回未満なら間隔と偏差は空になります。",
    "Jitter is start interval minus period. Fewer than two starts give empty intervals and jitter.",
  ));
  return () => ({ [k]: { field: pick.value } });
}
function integerFields(prefix, spec, fields) {
  const controls = fields.map(([key, min, max, label]) => {
    const caption = el(panel, "label", label);
    const input = el(panel, "input");
    caption.htmlFor = input.id = prefix + key;
    input.type = "number";
    input.min = min;
    input.max = max;
    input.step = 1;
    input.value = spec[key];
    input.title = label + " · " + min + " – " + max + t(" の整数", " (integer)");
    return { key, input };
  });
  return () => {
    const values = {};
    for (const { key, input } of controls) {
      if (!Number.isInteger(input.valueAsNumber) || !input.validity.valid) {
        input.focus();
        throw Error(input.title);
      }
      values[key] = input.valueAsNumber;
    }
    return values;
  };
}
function periodicForm(spec) {
  el(panel, "p", t(
    "仮想時計で各回の処理時間の配列から開始時刻を求めます。入力は 0～60000000 µs の整数で、最大10万件です。",
    "Simulate start times on a virtual clock. Supply up to 100,000 integer work durations of 0–60000000 µs.",
  ));
  const mode = choiceField("waitMode", t("待機方式", "Wait mode"), waitModes(), spec.mode);
  const hint = el(panel, "small");
  mode.onchange = () => {
    hint.textContent = mode.value === "boundary"
      ? t("時刻0を基準に、過ぎた境界を飛ばして次の周期に合わせます。",
          "Align to period boundaries from time zero and skip missed boundaries.")
      : t("各回の処理完了から指定した周期だけ待ちます。",
          "Wait one full period after each iteration finishes.");
  };
  mode.onchange();
  const read = integerFields("timing_", spec, [
    ["period_us", 1, 60000000, t("設定周期 (µs)", "Period (µs)")],
    ["offset_us", 0, 60000000, t("初回開始時刻 (µs)", "First start (µs)")],
  ]);
  return () => ({ periodic: { mode: mode.value, ...read() } });
}
function pipelineForm(spec) {
  el(panel, "p", t(
    "仮想時間で配列を順番に記録します。キューが満杯で待機期限を超えると実行を中止します。",
    "Record the array in order using virtual time. If the queue stays full past the deadline, the run stops.",
  ));
  const read = integerFields("pipe_", spec, [
    ["capacity", 1, 65536, t("キュー容量", "Queue capacity")],
    ["period_ms", 1, 60000, t("生成周期 (ms)", "Producer period (ms)")],
    ["service_ms", 0, 60000, t("記録処理時間 (ms)", "Recorder service time (ms)")],
    ["timeout_ms", 0, 60000, t("送信待機期限 (ms)", "Send timeout (ms)")],
    ["display_every", 0, 1000000, t("最新値の通知間隔 (件)", "Preview every N samples")],
  ]);
  el(panel, "small", t(
    "0 で通知を停止します。1 以上の場合は最後の値も通知します。記録は全件残ります。",
    "Zero disables preview. Otherwise the last value is always included. Recording keeps every sample.",
  ));
  return () => ({ pipeline: read() });
}
function checkCaseTypes(arms, fallback) {
  function kind(value) {
    if (Array.isArray(value)) return "array";
    if (value?.dtype) {
      if (Array.isArray(value.values)) return "vector:" + value.dtype;
      return value.dtype === "f64" ? "number" : "scalar:" + value.dtype;
    }
    return typeof value;
  }
  const values = Object.values(arms);
  if (fallback !== undefined) values.push(fallback);
  const expected = kind(values[0]);
  if (values.some(value => kind(value) !== expected))
    throw Error(t("全出力の型を統一してください", "Use one value type for all outputs"));
}

// Both editors keep a separate original key for each row. A textarea exposes
// CR and CRLF as LF even when the user only changed the corresponding output.
function caseRows(list, arms) {
  if (Object.keys(arms).length > 200) return pagedCaseRows(list, arms);
  const readers = new WeakMap();
  const originals = new Map();
  function add(key, value) {
    const row = el(list, "div", undefined, "row");
    const k = field("", key, true, row);
    const initial = k.value;
    const readKey = () => k.value === initial ? key : k.value;
    k.className = "key";
    k.style.flex = "1";
    k.setAttribute("aria-label", t("キー", "Key"));
    function describe() {
      k.rows = k.value.includes("\n") ? 3 : 1;
      k.title = k.rows > 1 ? str(readKey()) : "";
    }
    describe();
    k.oninput = describe;
    const v = field("", str(value), false, row);
    v.className = "val";
    v.setAttribute("aria-label", t("出力値", "Output value"));
    readers.set(row, () => [readKey(), caseArmValue(v.value)]);
    button(row, "×", () => {
      if (!composing) row.remove();
    }).title = t("ケースを削除", "Remove case");
    return k;
  }
  for (const [key, value] of Object.entries(arms)) {
    const field = add(key, value);
    originals.set(key, field.parentNode);
  }
  function follow(key) {
    const row = originals.get(key);
    return row?.parentNode === list ? readers.get(row)()[0] : null;
  }
  function read(fallback) {
    const entries = Array.from(list.children, row => readers.get(row)());
    if (new Set(entries.map(([key]) => key)).size !== entries.length)
      throw Error(t("重複キーを修正してください", "Duplicate key"));
    const spec = { arms: Object.fromEntries(entries), default: caseArmValue(fallback.value) };
    checkCaseTypes(spec.arms, spec.default);
    return spec;
  }
  return { add, read, follow, at: i => list.children[i]?.querySelector("textarea.key") };
}

function caseForm(c) {
  el(panel, "label", t("キー  /  値（JSON）", "Key  /  Value (JSON)"));
  const rows = languageCaseRows(el(panel, "div"), c.arms);
  button(panel, t("＋ ケース", "＋ Case"), () => {
    if (!composing) rows.add("", c.default).focus();
  });
  const fallback = field(t("既定値", "Default"), str(c.default));
  fallback.classList.add("caseDraftDefault");
  return () => ({ case: rows.read(fallback) });
}
function inspect() {
  panel.replaceChildren();
  const n = selected.size === 1 ? node([...selected][0]) : null;
  if (!n) {
    if (selected.size)
      el(panel, "b", selected.size + t(" 個を選択中", " selected"));
    else {
      el(panel, "b", t("操作ガイド", "Quick guide"));
      for (const s of [
        t(
          "空白を右クリックすると、配線図では関数やループ、操作パネルでは制御器や表示器を選べます。",
          "Right-click blank space on the diagram for functions and loops, or on the front panel for controls and indicators.",
        ),
        t(
          "右の出力端子、左の入力端子の順にクリックします。同じ出力から別の入力につなぐと分岐します。",
          "Click a right-hand output, then a left-hand input. Reuse the same output to branch a wire.",
        ),
        t(
          "「検証」で型エラーの赤い破線が出たら、入力端子にポインターを合わせて理由を確認し、つなぎ直します。",
          "Choose Check. If a red dashed wire indicates a type error, hover over the input for details and reconnect it.",
        ),
        t(
          "Shift で複数選択して右クリックすると部品化できます。ダブルクリックで内部を開きます。",
          "Shift-select nodes and right-click to extract. Double-click to open a body.",
        ),
        t(
          "設定変更後は「適用」を押してください。",
          "Press Apply after changing properties.",
        ),
      ])
        el(panel, "p", s);
      el(
        panel,
        "p",
        t(
          "配線を右クリックして停止点やプローブを設定し、F5 でデバッグを開始します。",
          "Right-click a wire to set breakpoints and probes, then press F5 to debug.",
        ),
      );
      el(
        panel,
        "p",
        t(
          "「並べて表示」で配線図を見ながら入力を変更し、実行できます。波形の例は waveform を選びます。",
          "Choose Side by side to change inputs and run while viewing the diagram. Try waveform for a plot.",
        ),
      );
      button(panel, "ONM  ·  Licenses", () => $("licenses").showModal());
    }
  } else {
    const k = op(n);
    const row = el(panel, "div", undefined, "nodeTitle");
    icon(row, k);
    el(row, "b", title(k));
    el(panel, "small", n.id + "  ·  " + items.get(k).sig);
    if (booleanOps.has(k))
      el(panel, "p", k === "bool_not"
        ? t("真偽値を反転します。数値の 0 や 1 は使えません。",
            "Inverts a boolean. Numeric 0 and 1 are not accepted.")
        : t("両方の真偽値が揃うまで待ちます。どちらの入力のエラーも伝わります。",
            "Waits for both boolean inputs. Errors from either input propagate."));
    if (k === "bit_shift") el(panel, "p", t(
      "空いた位置を 0 で埋め、幅を超えたビットを捨てます。移動量 k が入力のビット幅以上なら BIT_RANGE になります。",
      "Vacated bits are zero-filled and shifted-out bits are discarded. A shift k at least as large as the input width gives BIT_RANGE."));
    else if (k === "bit_rotate") el(panel, "p", t(
      "端から出たビットを反対側に戻します。回転量 k を入力のビット幅で割った余りだけ回転します。",
      "Bits wrap to the opposite end. The rotation amount is k modulo the input width."));
    else if (k === "bit_extract") el(panel, "p", t(
      "最下位ビットを 0 として、位置 p から上位へ n ビットを取り出し、右詰めします。n が 0 または範囲が入力幅を超えると BIT_RANGE になります。",
      "Bit 0 is the least significant. Extract n bits starting at p toward higher bits and align them to the right. A zero count or a range outside the input width gives BIT_RANGE."));
    else if (bitwiseOps.has(k))
      el(panel, "p", k === "bit_not"
        ? t("整数のビット幅を保ち、符号ビットを含む全ビットを反転します。",
            "Flips every bit, including the sign bit, preserving the integer width.")
        : t("ビット幅と符号の有無が同じ整数を接続します。結果も同じ整数型です。",
            "Connect integers of matching width and signedness. The result keeps that integer type."));
    if (k === "negate" || k === "absolute")
      el(panel, "p", t("入力の型を保ちます。符号付き整数の最小値は範囲エラーになります。",
        "Preserves the input type. The minimum signed integer causes a range error."));
    if (realFunctions.has(k))
      el(panel, "p", t("入力と出力は有限の f64 です。", "Inputs and output must be finite f64 values."));
    if (k === "power") el(panel, "p", t(
      "x の y 乗を返します。底が 0 なら指数は正、底が負なら指数は整数に限ります。",
      "Returns x raised to y. A zero base requires a positive exponent and a negative base requires an integer exponent."));
    if (k === "sqrt") el(panel, "p", t(
      "負数は指定できません。+0 と −0 には +0 を返します。",
      "Negative inputs are invalid. Both +0 and −0 return +0."));
    if (k === "log") el(panel, "p", t(
      "x は正の値です。底 b が未配線なら自然対数 ln(x) を返します。底には 1 以外の正の値を接続してください。× で底の配線を外せます。",
      "Use a positive x. Leave b unwired for the natural logarithm ln(x), or connect a positive base other than 1. Click × to disconnect the base."));
    if (k === "exp") el(panel, "p", t("自然指数関数 eˣ を返します。", "Returns the natural exponential eˣ."));
    if (["sin", "cos", "tan"].includes(k))
      el(panel, "p", t("角度はラジアンで指定します。負の角度も使えます。", "Enter angles in radians. Negative angles are allowed."));
    if (k === "round_even") el(panel, "p", t(
      "最も近い整数値に丸め、ちょうど中間なら偶数を選びます。2.5 → 2、3.5 → 4、−2.5 → −2。出力は f64 のままです。",
      "Rounds to the nearest integer, choosing the even one at a tie. 2.5 → 2, 3.5 → 4, −2.5 → −2. The result stays f64."));
    if (k === "ceil") el(panel, "p", t(
      "x 以上の最小の整数値を f64 で返します。1.2 → 2、−1.2 → −1、−2 → −2。",
      "Returns the smallest integer greater than or equal to x as f64. 1.2 → 2, −1.2 → −1, −2 → −2."));
    if (k === "floor") el(panel, "p", t(
      "x 以下の最大の整数値を f64 で返します。1.2 → 1、−1.2 → −2、−2 → −2。",
      "Returns the largest integer less than or equal to x as f64. 1.2 → 1, −1.2 → −2, −2 → −2."));
    if (k === "iterations") el(panel, "p", t(
      "For ループに直接つなぐと、実際に完了した反復の回数を返します。早期終了した場合、停止条件が真になった反復も含みます。",
      "Connect directly to a For loop to get the completed iteration count. Early exit includes the iteration that made the stop condition true."));
    if (k === "tensor_stack") el(panel, "p", t(
      "同型の数値を1個以上つなぐと1次元配列になります。同型・同形の配列をつなぐと先頭に新しい軸を加え、入力順に積みます。末尾の空き端子で入力を追加できます。",
      "Connect one or more numbers of the same type for a rank-1 tensor, or stack tensors of the same type and shape along a new first axis in input order. Use the last free pin to add an input."));
    if (k === "tensor_stack_padded") el(panel, "p", t(
      "先頭は補完値です。以降に同じ要素型・次元数の配列を1個以上つなぎます。各軸の末尾を最大長まで補い、入力順に積みます。追加出力 valid は元の要素が真、補完箇所が偽の同形マスクです。",
      "Connect the fill value first, then one or more tensors with matching element type and rank. Each axis is padded at the end to its maximum length before stacking in input order. The valid output is a mask of the same shape, true for original elements and false for padding."));
    if (k === "make_set") el(panel, "p", t(
      "1次元の整数または真偽値配列から重複を除き、昇順に表示します。空配列も使えます。浮動小数点数は対象外です。16 要素を超えると先頭と末尾の 8 要素ずつを表示します。",
      "Removes duplicates from a rank-1 integer or boolean tensor and displays the elements in ascending order. Empty inputs are allowed. Floats are unsupported. Above 16 elements, only the first and last 8 are shown."));
    if (k === "set_count") el(panel, "p", t(
      "異なる要素の数を u64 で返します。空集合は 0 です。",
      "Returns the number of distinct elements as u64. An empty set returns 0."));
    if (k === "set_contains") el(panel, "p", t(
      "検索値が集合に含まれると真を返します。型変換は行いません。空集合では常に偽です。",
      "Returns true when the set contains the value. Types must match exactly. An empty set always returns false."));
    if (k === "to_bytes") el(panel, "p", t(
      "1次元の u8 配列を順番どおりにバイト列 (Bytes) にします。u8 ベクトルは先に形状変更で1次元配列にします。空列、0、UTF-8 として無効な値も保持します。",
      "Converts a rank-1 u8 tensor to Bytes in order. For a u8 vector, first use Reshape to make a rank-1 tensor. Empty sequences, zeros and invalid UTF-8 are preserved."));
    if (k === "from_bytes") el(panel, "p", t(
      "バイト列 (Bytes) を1次元の u8 配列に戻します。文字コード変換は行いません。",
      "Restores a rank-1 u8 tensor from Bytes without decoding the data as text."));
    if (k === "make_complex") el(panel, "p", t(
      "実部と虚部から複素数を作ります。両方が f32 なら f32、それ以外は f64 で両成分を保持します。整数には明示的な変換が必要です。",
      "Combines the real and imaginary parts. Both components use f32 if both inputs are f32, otherwise f64. Cast integer inputs explicitly."));
    if (k === "split_complex") el(panel, "p", t(
      "主出力は実部です。虚部は追加出力端子 imaginary で取得します。各成分の精度とゼロの符号を保ちます。",
      "The main output is the real part. Use the imaginary output port for the imaginary part. Both parts retain their precision and the sign of zero."));
    if (k === "random_uniform") el(panel, "p", t(
      "SplitMix64 v1 で 0 以上 1 未満の f64 を生成します。シード 0 も有効です。次の値には追加出力 state を接続してください。シミュレーション用で、暗号用途には使えません。",
      "SplitMix64 v1 generates an f64 in [0, 1). Zero is a valid seed. Connect the state output to the next generator to continue the sequence. For simulations only. Unsuitable for cryptography."));
    if (k === "reciprocal")
      el(panel, "p", t("1 ÷ x を f64 で返します。+0 と −0 はゼロ除算エラーになります。",
        "Returns 1 ÷ x as f64. Both +0 and −0 cause a division-by-zero error."));
    if (k === "clamp") el(panel, "p", t(
      "下限より小さい値は下限に、上限より大きい値は上限に制限します。下限が上限を超えるとエラーになります。",
      "Values below or above the bounds become the lower or upper bound respectively. A lower bound above the upper bound is an error."));
    if (k === "select") el(panel, "p", t(
      "両方の入力値が揃ってから条件に応じて選択します。選ばれなかった側のエラーも伝わります。",
      "Waits for both values before selecting one. Errors from either input propagate."));
    if (k === "equal" || k === "not_equal")
      el(panel, "p", t(
        "数値は許容差なしで比較します。真偽値、文字列、検索結果も同じ型同士で比較できます。未検出同士は等しく、位置 0 と未検出は異なります。",
        "Numbers are compared without tolerance. You can also compare two booleans, two strings or two search results. Two missing results are equal. Index 0 differs from a missing result."));
    else if (comparisonOps.has(k))
      el(panel, "p", t("左辺と右辺の数値を比較します。両方の型を正確に表せる共通型がない場合は明示的に変換してください。",
        "Compares the left and right numbers. Use an explicit cast if no common type can represent both types exactly."));
    if (k === "tensor_find") el(panel, "p", exactMatchHelp() + t(
      "。配列と同じ型の検索値を指定します。表示桁に丸めず、開始位置以降で最初に一致した位置を返します。",
      ". Use the tensor’s element type for the search value. Returns the first match at or after the start without rounding to displayed digits."));
    if (k === "bool_all") el(panel, "p", t(
      "全軸のすべての値が true の場合に true を返します。空配列でも true です。",
      "Returns true when every element across all axes is true. An empty tensor also returns true."));
    if (k === "tensor_mask") el(panel, "p", t(
      "同じ長さの真偽値配列で true の位置の値を入力順に抽出します。元の位置は追加出力端子 indices から取得できます。",
      "Use a mask of the same length. Values at true positions retain input order. Connect an Output port with ID indices for the original positions."));
    if (k === "text_replace") el(panel, "p", t(
      "原文を左から検索し、重ならない一致をすべて置換します。置換後の語は再検索しません。検索語が空なら EMPTY_NEEDLE になります。主出力は置換後の文字列です。置換回数は追加出力端子 count で取得します。",
      "Replaces all non-overlapping matches from left to right without searching inserted text. An empty search gives EMPTY_NEEDLE. The main output is the resulting text. Connect an Output port with ID count for the number of replacements."));
    if (k === "text_find") el(panel, "p", t(
      "開始位置以降で最初に一致した位置を Unicode スカラー単位で返します。正規表現は使わず、空の検索語は受け付けません。",
      "Returns the first literal match at or after the start in Unicode scalar units. The search text must be nonempty."));
    if (k === "tensor_stride") el(panel, "p", t(
      "開始位置から指定した間隔で要素を取り出します。開始位置が配列の長さなら空配列、間隔が 0 なら STEP_ZERO になります。",
      "Takes elements at the specified interval from the start position. Starting at the array length returns an empty tensor. A zero step gives STEP_ZERO."));
    if (k === "tensor_extrema") el(panel, "p", t(
      "主出力は最大値です。追加出力端子を直接つなぐと、最大値の位置・最小値・最小値の位置を選べます。同値では先頭を選び、空配列はエラーになります。",
      "The main output is the maximum. Connect an Output port directly to select its index, the minimum or the minimum’s index. Ties use the first occurrence. Empty tensors cause an error."));
    if (hasRemovedPort(n)) el(panel, "p", t(
      "主出力には残りの配列が出ます。取り出した部分を1次元配列で受け取るには、このノードに追加出力端子を直接つなぎ、ID に removed を指定します。",
      "The main output is the remaining tensor. Connect an Output port directly to this node with ID removed to get the extracted elements as a rank-1 tensor."));
    if (k === "tensor_unique") el(panel, "p", t(
      "値を許容差なしで比較し、最初の出現順に1件ずつ残します。+0 と −0 は同じ値として先に現れた符号を保ちます。",
      "Compares values exactly, with no tolerance. Keeps the first occurrence of each value in input order. +0 and −0 compare equal and retain the first sign."));
    if (k === "tensor_shape") el(panel, "p", t("軸ごとの長さを軸順に返します。形状 [0,4] では [0,4] です。",
      "Returns lengths in axis order, including empty axes. Shape [0,4] gives [0,4]."));
    if (k === "tensor_count") el(panel, "p", t("全軸の長さの積を返します。形状 [0,4] では 0 です。",
      "Returns the product of all axis lengths. Shape [0,4] gives 0."));
    if (k === "transpose") el(panel, "p", t("2次元配列の行と列を交換します。位置 [i,j] は [j,i] に移ります。",
      "Swaps the rows and columns of a rank-2 tensor. Position [i,j] becomes [j,i]."));
    frameButton(panel, n);
    const label = field(t("ラベル", "Label"), n.label || "");
    if (["case", "enum_case", "enum_select"].includes(k)) label.classList.add("caseDraftLabel");
    let read = () => n.op;
    if (isBranch(k)) branchPanel(panel, n);
    else if (k === "case") read = caseForm(n.op.case);
    else if (k === "collect") read = collectForm(n);
    else if (k === "array_trip_count") read = tripCountForm(n.op.array_trip_count);
    else if (k === "in_range") read = rangeForm(n.op.in_range);
    else if (k === "inverse_trig") read = inverseTrigForm(n.op.inverse_trig);
    else if (k === "rng_state") read = rngStateForm(n.op.rng_state);
    else if (k === "bit_set") read = bitSetForm(n.op.bit_set);
    else if (k === "fixed_point") read = fixedPointForm(n);
    else if (k === "div_rem") read = divRemForm(n.op.div_rem);
    else if (k === "bool_tensor") read = booleanTensorForm(n.op.bool_tensor);
    else if (k === "timestamp" || k === "split_timestamp") read = timestampForm(k, n.op[k]);
    else if (k === "path") read = pathForm(n.op.path);
    else if (k === "text_case" || k === "text_trim") read = textTransformForm(k, n.op[k]);
    else if (hasBitDirection(k)) read = bitDirectionForm(k, n.op[k]);
    else if (k === "enum_select") read = enumSelectForm(n.op.enum_select);
    else if (k === "enum_case") read = enumCaseForm(n);
    else if (["reshape", "nd_index", "tensor_fill", "tensor_replace", "tensor_reverse",
      "tensor_slice", "tensor_insert", "tensor_concat", "tensor_sort", "tensor_rotate", "tensor_delete", "tensor_split", "tensor_channels"].includes(k))
      read = tensorForm(k, n.op[k]);
    else if (k === "pipeline") read = pipelineForm(n.op.pipeline);
    else if (k === "periodic") read = periodicForm(n.op.periodic);
    else if (k === "stream_tap" || k === "timing_tap") read = tapForm(k, n.op[k]);
    else if (k === "constant") {
      const c = n.op.constant;
      const text = typeof c === "string";
      const typed = typeof c?.value === "string";
      const bytes = isByteVector(c);
      const byteIndex = numericKinds.length + 2;
      const mode = el(panel, "select");
      mode.id = "constantKind";
      mode.style.marginTop = "12px";
      options(mode, [t("文字列", "Text"), t("数値・真偽・配列", "Number / bool / array"),
        ...numericKinds, t("バイト列 (u8[])", "Bytes (u8[])")],
        text ? 0 : bytes ? byteIndex : typed ? numericKinds.indexOf(c.dtype) + 2 : 1);
      const f = field(t("値", "Value"), text ? c : typed ? c.value : str(bytes ? c.values : c), true);
      f.id = "constantValue";
      const hint = el(panel, "small", t(
        "0～255 の整数配列を指定します。例 [65,240,159,152,128,66]",
        "Enter integers from 0 to 255, e.g. [65,240,159,152,128,66].",
      ));
      mode.onchange = () => { hint.hidden = mode.selectedIndex !== byteIndex; };
      mode.onchange();
      read = () => {
        const index = mode.selectedIndex;
        if (index === byteIndex) return { constant: byteVectorLiteral(f.value) };
        const constant = index >= 2 ? numericLiteral(numericKinds[index - 2], f.value)
          : index ? parse(f.value) : f.value;
        if (constant && (Object.hasOwn(constant, "seconds") || Object.hasOwn(constant, "nanos")))
          throw Error(t("時刻の合成ノードを使用してください。", "Use a Timestamp node."));
        if (constant && (Object.hasOwn(constant, "set") || Object.hasOwn(constant, "bool_set")))
          throw Error(t("集合生成ノードを使用してください。", "Use a Make set node."));
        if (constant && Object.hasOwn(constant, "bytes"))
          throw Error(t("バイト列への変換ノードを使用してください。", "Use a To bytes node."));
        if (constant && Object.hasOwn(constant, "absolute"))
          throw Error(t("パスノードを使用してください。", "Use a Path node."));
        if (constant && Object.hasOwn(constant, "bits"))
          throw Error(t("ビット集合ノードを使用してください。", "Use a Bit set node."));
        if (constant && Object.hasOwn(constant, "fraction_bits"))
          throw Error(t("固定小数点ノードを使用してください。", "Use a Fixed point node."));
        if (constant && (Object.hasOwn(constant, "real") || Object.hasOwn(constant, "imaginary")))
          throw Error(t("複素数合成ノードを使用してください。", "Use a Make complex node."));
        if (constant && Object.hasOwn(constant, "state"))
          throw Error(t("乱数状態ノードを使用してください。", "Use an RNG state node."));
        if (constant && Object.hasOwn(constant, "index"))
          throw Error(t("検索結果は定数に指定できません。", "Search results cannot be constants."));
        if (constant?.shape && constant?.values)
          throw Error(t("真偽値配列ノードを使用してください。", "Use a Boolean tensor node."));
        if (constant?.shape && constant?.data)
          throw Error(t("型付きベクトルを形状変更ノードに接続してください。", "Connect a typed vector to Reshape."));
        return { constant };
      };
    } else if (k === "cast") {
      el(panel, "label", t("変換先", "Target type"));
      const kind = el(panel, "select");
      kind.id = "castKind";
      options(kind, numericKinds, numericKinds.indexOf(n.op.cast.dtype));
      el(panel, "label", t("丸め方式", "Rounding"));
      const rounding = el(panel, "select");
      rounding.id = "castRounding";
      options(rounding, [t("正確な値のみ", "Exact only"), t("最近接偶数", "Nearest even")],
        n.op.cast.rounding === "nearest_even" ? 1 : 0);
      read = () => ({ cast: { dtype: numericKinds[kind.selectedIndex],
        rounding: rounding.selectedIndex ? "nearest_even" : "exact" } });
    } else if (k === "call") {
      button(panel,t("端子ヘルプ","Port help"),() => openPortHelp(defs()[pick.selectedIndex] ?? n.op.call)).id = "portHelpOpen";
      if (!scope) button(panel,t("配線型で選択…","Choose by input types…"),() => openBinding(n.id)).id = "bindOpen";
      const pick = el(panel, "select");
      pick.style.cssText = "margin-top:12px;width:100%";
      options(
        pick,
        defs().map((d) => d.id + " @" + d.version),
        defs().findIndex((d) => same(d, n.op.call)),
      );
      pick.id = "callTarget";
      button(panel,t("入力端子IDでつなぎ替え…","Reconnect by input ID…"),() => openPortRewire(n,defs()[pick.selectedIndex],label.value !== (n.label || "") || after.value !== str(n.after || []))).id = "rewireOpen";
      read = () => ({ call: ref(defs()[pick.selectedIndex]) });
    } else if (k === "port" && node(n.inputs?.[0])?.op === "tensor_stack_padded") {
      read = outputPortPicker(n.op.port, new Map([["valid", ["有効マスク", "Validity mask"]]]),
        t("元の要素は真、補完箇所は偽です。", "True for original elements and false for padding."),
        t("有効マスクの出力 ID は valid です。", "Use valid for the validity mask."), "stackPortId");
    } else if (k === "port" && node(n.inputs?.[0])?.op.split_timestamp) {
      read = outputPortPicker(n.op.port, new Map([["nanos", ["ナノ秒", "Nanoseconds"]]]),
        t("基準を変えてもナノ秒は変わりません。", "Changing the epoch preserves nanoseconds."),
        t("ナノ秒の出力 ID は nanos です。", "Use nanos for the nanoseconds output."), "timestampPortId");
    } else if (k === "port" && node(n.inputs?.[0])?.op === "split_complex") {
      read = outputPortPicker(n.op.port, new Map([["imaginary", ["虚部", "Imaginary part"]]]),
        t("実部と同じ精度で虚部を返します。", "Returns the imaginary part at the same precision as the real part."),
        t("虚部の出力 ID は imaginary です。", "Use imaginary for the imaginary part."), "complexPortId");
    } else if (k === "port" && node(n.inputs?.[0])?.op === "random_uniform") {
      read = outputPortPicker(n.op.port, new Map([["state", ["次状態", "Next state"]]]),
        t("次の一様乱数ノードに接続して同じ系列を続けます。", "Connect to the next generator to continue the sequence."),
        t("次状態の出力 ID は state です。", "Use state for the next state output."), "rngPortId");
    } else if (k === "port" && node(n.inputs?.[0])?.op.div_rem) {
      read = outputPortPicker(n.op.port, new Map([["remainder", ["余り", "Remainder"]]]),
        t("商と同じ整数型で余りを返します。", "Returns the remainder in the same integer type as the quotient."),
        t("余りの出力 ID は remainder です。", "Use remainder for the remainder output."), "numericPortId");
    } else if (k === "port" && node(n.inputs?.[0])?.op === "tensor_mask") {
      read = outputPortPicker(n.op.port, new Map([["indices", ["元の添字", "Original indices"]]]),
        t("0 起点の位置を1次元の u64 配列で返します。", "Returns zero-based indices as a rank-1 u64 tensor."),
        t("元の添字の出力 ID は indices です。", "Use indices for the original positions."));
    } else if (k === "port" && node(n.inputs?.[0])?.op === "text_replace") {
      read = outputPortPicker(n.op.port, new Map([["count", ["置換回数", "Replacement count"]]]),
        t("置換回数を u64 で返します。", "Returns the replacement count as u64."),
        t("置換回数の出力 ID は count です。", "Use count for the replacement count."), "textPortId");
    } else if (k === "port" && node(n.inputs?.[0])?.op.tensor_channels) {
      read = channelPortForm(n.op.port, node(n.inputs[0]).op.tensor_channels);
    } else if (k === "port" && node(n.inputs?.[0])?.op === "tensor_extrema") {
      read = extremaPortForm(n.op.port);
    } else if (k === "port" && hasRemovedPort(node(n.inputs?.[0]))) {
      const title = t("追加出力 ID", "Output port ID");
      const id = field(title, n.op.port.id);
      id.id = "tensorPortId";
      id.setAttribute("aria-label", title);
      el(panel, "small", t("removed で取り出した1次元配列を受け取ります。",
        "Use removed to get the extracted rank-1 tensor."));
      read = () => {
        if (id.value !== "removed")
          throw Error(t("追加出力 ID は removed を指定してください。", "Use removed as the output port ID."));
        return { port: { ...n.op.port, id: id.value } };
      };
    } else if (typeof n.op === "object") {
      const f = field(
        t("設定（JSON）", "Settings (JSON)"),
        str(n.op[k], null, 2),
        true,
      );
      read = () => {
        const v = parse(f.value);
        if (k === "param" && v?.ty?.bool_tensor)
          throw Error(t("真偽値配列は引数にできません。", "Boolean tensors cannot be parameters."));
        if (k === "param" && v?.ty === "timestamp")
          throw Error(t("時刻は引数にできません。", "Timestamps cannot be parameters."));
        if (k === "param" && (v?.ty === "bool_set" || (v?.ty && Object.hasOwn(v.ty, "set"))))
          throw Error(t("集合は引数にできません。", "Sets cannot be parameters."));
        if (k === "param" && v?.ty === "bytes")
          throw Error(t("バイト列 (Bytes) は引数にできません。", "Bytes cannot be parameters."));
        if (k === "param" && v?.ty === "path")
          throw Error(t("パスは引数にできません。", "Paths cannot be parameters."));
        if (k === "param" && v?.ty?.bit_set)
          throw Error(t("ビット集合は引数にできません。", "Bit sets cannot be parameters."));
        if (k === "param" && isFixedType(v?.ty))
          throw Error(t("固定小数点数は引数にできません。", "Fixed-point values cannot be parameters."));
        if (k === "param" && v?.ty?.complex)
          throw Error(t("複素数は引数にできません。", "Complex numbers cannot be parameters."));
        if (k === "param" && v?.ty === "rng_state")
          throw Error(t("乱数状態は引数にできません。", "RNG states cannot be parameters."));
        if (k === "param" && v?.ty === "index_option")
          throw Error(t("検索結果は引数に指定できません。", "Search results cannot be parameters."));
        if (
          !v ||
          typeof v !== "object" ||
          Array.isArray(v) ||
          (k === "sequence" && !Array.isArray(v.steps))
        )
          throw Error(t("設定を確認してください", "Invalid settings"));
        return { [k]: v };
      };
    }
    const after = field(
      t("先行ノード ID（JSON）", "Run after IDs (JSON)"),
      str(n.after || []),
    );
    if (["case", "enum_case", "enum_select"].includes(k)) after.classList.add("caseDraftAfter");
    button(
      panel,
      t("適用", "Apply"),
      () =>
        change(() => {
          const a = parse(after.value);
          if (!Array.isArray(a) || a.some((x) => typeof x !== "string"))
            throw Error(t("ID の配列が必要です", "Expected ID array"));
          const updated=read();
          if(k==="acquire"){
            const spec=updated.acquire;
            if(!Array.isArray(spec.plan?.channels)||!Number.isInteger(spec.channel)||!spec.plan.channels[spec.channel])
              throw Error(t("端子設定が不正です","Invalid channel"));
            for(const peer of nodes()){
              if(peer!==n && peer.op.acquire?.plan?.name===n.op.acquire.plan.name)
                peer.op.acquire.plan=clone(spec.plan);
            }
          }
          n.op = updated;
          n.label = label.value;
          n.after = a;
        }),
      "primary",
    );
    for (const r of [
      n.op.call,
      n.op[k]?.body,
      ...(n.op.sequence?.steps || []),
      n.op.sequence?.cleanup,
    ]) {
      const d = lookup(r);
      if (d) button(panel, "↗ " + d.id, event => {
        if (!event.currentTarget.isConnected) return;
        if (k === "call") openCallFrame(n, d);
        else go(defs().indexOf(d) + 1);
      });
    }
    for (let i = 0; i < count(n); i++) {
      const id = n.inputs?.[i];
      const arg = k === "call" ? params(lookup(n.op.call))[i] : null;
      const caption =
        arg?.label ||
        arg?.id ||
        inputCaption(k, i) ||
        (k === "for_loop"
          ? [t("回数", "Count"), t("初期値", "Initial")][i]
          : k === "while_loop" && i === 0
            ? t("初期値", "Initial")
            : null);
      const r = el(panel, "div", undefined, "row");
      el(
        r,
        "small",
        "#" + (i + 1) + " " + (caption || "") + " ← " + (id || "—"),
      );
      if (id && node(id)) routeButton(r,n,i);
      if (id) {
        const disconnect = button(r, "×", () => connect(n, i, ""));
        if (hasListPins(k)) {
          disconnect.dataset.disconnect = listPort(k, i);
          disconnect.setAttribute("aria-label", t("配線を外す · ", "Disconnect · ") + caption);
        }
        if (k === "log" && i === 1) {
          disconnect.id = "disconnectLogBase";
          disconnect.setAttribute("aria-label", t("底の配線を外す", "Disconnect base"));
        }
      }
    }
  }
  if (selected.size) {
    el(panel, "hr");
    if (selected.size > 1)
      button(panel, t("左揃え", "Align left"), alignLeft).dataset.action = "align-left";
    button(panel, t("サブグラフ化", "Extract subgraph"), extract);
    button(panel, t("削除", "Delete"), remove, "error");
  }
  if (scope) {
    el(panel, "hr");
    const d = current();
    el(panel, "b", d.id + " @" + d.version);
    const output = field(t("主出力 ID", "Output ID"), d.output),
      extra = field(
        t("追加出力 ID（JSON）", "Exports (JSON)"),
        str(d.exports || []),
      ),
      until = field(t("停止条件 ID", "Stop ID"), d.stop || "");
    button(panel, t("端子を適用", "Apply ports"), () =>
      change(() => {
        const a = parse(extra.value);
        if (!Array.isArray(a) || a.some((x) => typeof x !== "string"))
          throw Error(t("ID の配列が必要です", "Expected ID array"));
        checkStopChange(d, until.value);
        d.output = output.value;
        d.exports = a;
        d.stop = until.value || null;
      }),
    );
  }
}
function commitPanel() {
  return !composing && ($("dashboard").hidden || dashboardApply(false));
}
$("split").onclick = () => showDashboard(true, true);
$("diagram").onclick = () => showDashboard(false);
$("front").onclick = () => showDashboard(true);
$("lang").onclick = () => {
  if (commitPanel()) {
    en = !en;
    renderCaseLanguage();
  }
};
function cancelJob() {
  if (job?.cooperative) {
    if (job.stopping) return;
    job.stopping = true;
    job.pausePending = false;
    if (job.pauseTicket) {
      job.pauseTicket = null;
      armRunTimer(job);
    }
    syncRunStatus();
    // Keep edit/save shortcuts and clicks from terminating the worker mid-cleanup.
    const wait = job.waitDialog = document.createElement("dialog");
    wait.textContent = $("status").textContent;
    wait.setAttribute("aria-label", wait.textContent);
    wait.oncancel = event => event.preventDefault();
    document.body.append(wait);
    wait.showModal();
    job.postMessage({cancel:true});
  } else if (job) {
    stop();
    fail(t("停止しました", "Stopped"));
  }
}
$("toolbarStop").onclick = () => {
  if (job) cancelJob();
  else if (debugEnabled("stop")) debugDispatch("stop");
};
$("toolbarPause").onclick = () => {
  if (job) return pauseRun();
  if (debugEnabled("stop")) debugDispatch(dbg.state === "paused" ? "continue" : "pause");
};
$("run").onclick = () => {
  if (job) cancelJob();
  else if (!composing && !dbg.worker) {
    if ($("dashboard").hidden) execute(true);
    else dashboardApply(true);
  }
};
$("check").onclick = () => commitPanel() && execute(false);
$("trace").onclick = () => {
  trace = !trace;
  report();
};
$("fit").onclick = fit;
$("in").onclick = () => zoom(1.2);
$("out").onclick = () => zoom(1 / 1.2);
$("undo").onclick = () => travel(undo, redo);
$("redo").onclick = () => travel(redo, undo);
$("where").onchange = (e) => {
  resetFrames();
  go(e.target.selectedIndex);
};
$("search").oninput = palette;
const replaceOK = () =>
  commitPanel() &&
  (!dirty ||
    confirm(t("未保存の変更を破棄しますか？", "Discard unsaved changes?")));
$("example").onchange = (e) => {
  const i = e.target.selectedIndex;
  e.target.selectedIndex = 0;
  if (!i || !replaceOK()) return;
  const key = Object.keys(examples)[i - 2];
  if (i === 1)
    load(
      { schema_version: 2, graph: { nodes: [] }, subgraphs: [], layout: {} },
      "untitled",
    );
  else load(examples[key], key);
};
$("open").onclick = () => $("file").click();
$("save").onclick = () => commitPanel() && execute(false, null, null, true);
// IME notifications from two fields can overlap. A late end only retires
// its own field, even if another one has since gained focus.
const activeCompositions = new Map();
const removedEditor = new MutationObserver(refreshCompositions);
function refreshCompositions() {
  for (const field of activeCompositions.keys())
    if (!field.isConnected) activeCompositions.delete(field);
  composing = activeCompositions.size > 0;
  if (!composing) removedEditor.disconnect();
}
document.addEventListener("compositionstart", (e) => {
  const field = e.target;
  if (activeCompositions.has(field)) return;
  const { value, selectionStart: start, selectionEnd: end, selectionDirection } = field;
  activeCompositions.set(field, e.isTrusted && start != null && end > start
    ? { value, start, end, selectionDirection } : null);
  composing = true;
  // Removing the composing field can swallow compositionend altogether.
  removedEditor.observe(document.body, { childList: true, subtree: true });
}, true);
document.addEventListener("compositionupdate", (e) => {
  // Chromium's compositionend can be untrusted even for native input.
  const original = activeCompositions.get(e.target);
  if (original) original.cancelled = e.isTrusted && e.data === "";
}, true);
document.addEventListener("compositionend", (e) => {
  const field = e.target;
  const original = activeCompositions.get(field);
  activeCompositions.delete(field);
  refreshCompositions();
  // Chromium can delete the selected range when cancelling its replacement.
  // Keep native commits and independent DOM edits. Never focus a stale field.
  if (original?.cancelled && e.data === "") {
    const { value, start, end, selectionDirection } = original;
    if (field.value === value.slice(0, start) + value.slice(end)) field.value = value;
    if (field.value === value) field.setSelectionRange(start, end, selectionDirection);
  }
}, true);

// A button press can blur the editor and finish composition before click.
// Let focus move naturally, but consume that gesture, not a subsequent press.
const composingPresses = new WeakMap();
document.addEventListener("pointerdown", (e) => {
  const action = e.target.closest?.("button");
  if (!action) return;
  composingPresses.delete(action);
  if (composing && e.button === 0) {
    composingPresses.set(action, {
      pointer: e.pointerId,
      running: action === $("run") || action === $("toolbarStop") ? job : null,
    });
    e.stopImmediatePropagation();
  }
}, true);
document.addEventListener("pointercancel", (e) => {
  const action = e.target.closest?.("button");
  if (action) composingPresses.delete(action);
}, true);
document.addEventListener("click", (e) => {
  const action = e.target.closest?.("button");
  if (!action) return;
  const press = composingPresses.get(action);
  const blocked = e.detail > 0 && press !== undefined &&
    (e.pointerId === undefined || press.pointer === e.pointerId);
  if (blocked) composingPresses.delete(action);
  // Allow stopping only the worker that was running at pointerdown.
  // A finished worker must not turn the same click into a new run.
  if ((action === $("run") || action === $("toolbarStop")) && job && (!blocked || press.running === job)) return;
  if (composing || blocked) {
    e.preventDefault();
    e.stopImmediatePropagation();
  }
}, true);
document.onkeydown = (e) => {
  if (
    $("caseFrame") ||
    !diagramActive() || e.target.closest?.("#dashboard") ||
    e.isComposing ||
    composing ||
    e.keyCode === 229 ||
    e.defaultPrevented ||
    e.target.isContentEditable ||
    e.target.closest?.("input,textarea,select,dialog,[contenteditable],.loopExpand,.loopBodyNode,.inlineCaseBody,.inlineBranchBody,.inlineSequenceBody,.sequencePages,.loopHistoryButton,.loopCollectButton,.loopStopButton,.loopIterationButton,.loopConstantEdit,.loopTarget,.innerOutput,.innerInput,.innerTerminal,.loopAddNode,.loopResetLayout") ||
    document.querySelector("dialog[open]")
  )
    return;
  if (e.key === "Escape") {
    wire = null;
    $("menu").hidden = true;
    draw();
  }
  if (e.key.toLowerCase() === "f" && !e.ctrlKey && !e.metaKey) fit();
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") {
    e.preventDefault();
    $("redo").click();
  }
  if (e.key === "Delete" && e.target.closest?.(".loopRemoveInput,.loopInlet,.loopIndexInlet,#panel,#lang,#cyclesOpen,#transfersOpen,#debugSettingsOpen,#regressionOpen,#reportOpen")) return;
  if (e.key === "Delete" && selected.size) remove();
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "z") {
    e.preventDefault();
    $(e.shiftKey ? "redo" : "undo").click();
  }
};
$("canvas").onwheel = (e) => {
  e.preventDefault();
  zoom(e.deltaY < 0 ? 1.1 : 1 / 1.1);
};
window.onresize = fit;
// Stagger auxiliary branches so that no data links run underneath the operators.
examples.bilingual.layout.onm3 = {
  main: Object.fromEntries(
    Object.entries({
      command: [0, 185],
      sample: [240, 185],
      gain: [240, 45],
      scaled: [480, 185],
      offset: [480, 45],
      corrected: [720, 185],
      show_value: [960, 185],
      characters: [240, 325],
      bytes: [240, 465],
      show_length: [960, 325],
      show_bytes: [960, 465],
    }).map(([id, [x, y]]) => [id, { x, y }]),
  ),
};
$("measurementOpen").onclick = openMeasurement;
$("signalOpen").onclick = openSignal;
$("syncCaptureOpen").onclick = openSyncCapture;

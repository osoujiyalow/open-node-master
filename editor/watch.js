// Watch state belongs to this view. Execution data stays in the debugger.
function renderWatch() {
  const root = $("watch");
  if (!dbg.open) return;
  const tab = root.dataset.tab || "probes";
  const oldPanel = root.querySelector(".watch-panel");
  const scrollTop = oldPanel?.id === "watch-" + tab ? oldPanel.scrollTop : 0;
  root.replaceChildren();

  const toolbar = el(root, "div", undefined, "watch-tabs");
  const states = {
    idle: t("待機", "Idle"),
    running: t("実行中", "Running"),
    paused: t("一時停止", "Paused"),
    done: t("完了", "Done"),
    stopped: t("停止", "Stopped"),
    error: t("エラー", "Error"),
  };
  const state = el(toolbar, "span", states[dbg.state]);
  state.id = "watch-state";
  state.dataset.state = dbg.state;
  state.setAttribute("role", "status");
  for (const [key, caption] of [
    ["probes", t("ウォッチ", "Watch") + " " + dbg.probes.size],
    [
      "breakpoints",
      t("ブレークポイント", "Breakpoints") + " " + dbg.breaks.size,
    ],
    ["measurements", t("計測", "Measurements")],
  ]) {
    const b = button(toolbar, caption, () => {
      root.dataset.tab = key;
      renderWatch();
      $(b.id).focus({ preventScroll: true });
    });
    b.id = "watch-tab-" + key;
    b.setAttribute("aria-pressed", key === tab);
  }
  const panel = el(root, "div", undefined, "watch-panel");
  panel.id = "watch-" + tab;
  if (dbg.error) el(panel, "div", dbg.error, "error").id = "watch-error";

  function location({ graph, id }) {
    const scopeName = graph
      ? graph.id + " v" + graph.version
      : t("メイン", "Main");
    return scopeName + " / " + id;
  }
  function locate(parent, entry) {
    const { graph, id } = entry;
    parent.dataset.node = id;
    parent.dataset.key = debugKey(graph, id);
    const cell = parent.tagName === "TR" ? parent.insertCell() : parent;
    const link = button(cell, location(entry), () => debugLocate(graph, id));
    link.dataset.action = "locate";
    link.title = t("ノードへ移動", "Go to node") + " · " + location(entry);
  }
  const at = dbg.state === "paused" && dbg.at;
  if (at && tab === "probes") {
    const paused = el(panel, "div");
    paused.id = "watch-at";
    locate(paused, at);
    el(paused, "span", at.path);
    el(
      paused,
      "span",
      t("フレーム ", "Frame ") +
        at.frame +
        t(" · 深さ ", " · Depth ") +
        at.depth +
        t(" · レベル ", " · Level ") +
        at.level,
    );
    const args = el(paused, "div");
    args.id = "watch-inputs";
    if (!at.inputs.length) el(args, "span", t("入力なし", "No inputs"));
    if (at.input_count)
      el(args, "span", t("先頭64入力のみ", "First 64 inputs only"));
    at.inputs.forEach((value, i) => {
      const input = el(args, "span");
      input.dataset.index = i;
      // Match the numbered pins and port help. Break conditions retain
      // their zero-based index, including existing saved expressions.
      const indexHint = t("停止条件の入力番号 ", "Breakpoint input index ") + i;
      input.title = indexHint;
      input.setAttribute("aria-description", indexHint);
      el(input, "span", t("入力 ", "In ") + (i + 1) + "  ");
      el(input, "code", debugValue(value));
    });
  }

  function duration(ns) {
    if (ns == null) return "—";
    if (ns < 1000) return ns + " ns";
    if (ns < 1e6) return (ns / 1000).toFixed(2) + " µs";
    return (ns / 1e6).toFixed(3) + " ms";
  }
  const measuring = tab === "measurements";
  const probing = tab === "probes";
  if (measuring) {
    const metrics = el(panel, "div", undefined, "watch-metrics");
    const bytes = (n) =>
      n == null ? "—" : n.toLocaleString(en ? "en-US" : "ja-JP") + " B";
    function metric(id, name, value) {
      const box = el(metrics, "span", name + " ");
      el(box, "b", value).id = "watch-" + id;
    }
    metric(
      "reserved",
      t("動的データ予約累計", "Dynamic bytes reserved (cumulative)"),
      bytes(dbg.reserved),
    );
    metric(
      "memory",
      t("WASM 線形メモリ容量", "WASM linear memory capacity"),
      bytes(dbg.memory),
    );
    metric(
      "total",
      t("実行時間", "Execution time"),
      duration(dbg.state === "done" ? dbg.ns : null),
    );
    el(
      panel,
      "div",
      t(
        "予約累計と線形メモリ容量は実際の RAM 使用量を示しません。",
        "The reservation counter and linear memory capacity do not measure actual RAM usage.",
      ),
      "watch-note",
    );
  }

  if (probing && dbg.state === "done" && result?.outputs) {
    const finished = el(panel, "div", undefined, "watch-metrics");
    el(finished, "b", t("出力", "Outputs"));
    for (const [id, value] of Object.entries(result.outputs))
      el(finished, "span", id + " = " + brief(value));
  }
  const source = measuring ? dbg.values : probing ? dbg.probes : dbg.breaks;
  if (!source.size) {
    const message = measuring
      ? t("完了したノードはありません。", "No nodes have completed.")
      : probing
        ? t(
            "ノードにプローブを設定すると、直近の出力が表示されます。",
            "Add a probe to a node to see its latest output.",
          )
        : t("ブレークポイントがありません。", "No breakpoints set.");
    el(panel, "div", message, "watch-note");
  } else {
    const table = el(panel, "table");
    const header = table.createTHead().insertRow();
    const titles = [t("ノード", "Node")];
    if (tab === "breakpoints") titles.push(t("入力条件", "Input condition"));
    if (probing) titles.push(t("直近の出力", "Latest output"));
    if (measuring) titles.push(t("実行パス", "Execution path"));
    if (probing || measuring)
      titles.push(t("完了回数", "Count"), t("直近の時間", "Last time"));
    if (!measuring) titles.push(t("解除", "Remove"));
    for (const title of titles) el(header, "th", title).scope = "col";
    const body = table.createTBody();
    for (const [key, entry] of source) {
      const row = body.insertRow();
      locate(row, entry);
      if (at && key === debugKey(at.graph, at.id))
        row.setAttribute("aria-current", "step");
      if (tab === "breakpoints") {
        const condition = button(
          row.insertCell(),
          entry.condition?.text || t("毎回 · 編集", "Always · Edit"),
          () => debugCondition(entry),
        );
        condition.dataset.action = "condition";
        condition.disabled = dbg.state === "running";
      }
      const latest = dbg.values.get(key);
      if (probing) {
        const cell = row.insertCell();
        const value = latest
          ? debugValue(latest.value)
          : t("未実行", "Pending");
        el(cell, "code", value, "watch-value");
        const history = button(cell, t("履歴", "History"), () => openProbeHistory(entry));
        history.dataset.action = "history";
        history.setAttribute("aria-haspopup","dialog");
        history.disabled = dbg.state === "running";
      }
      if (measuring) row.insertCell().textContent = entry.path;
      if (probing || measuring) {
        if (latest)
          row.title =
            latest.path + t(" · フレーム ", " · Frame ") + latest.frame;
        row.insertCell().textContent = latest?.count ?? 0;
        const timing = row.insertCell();
        timing.textContent = duration(latest?.ns);
        if (latest) timing.dataset.ns = latest.ns;
      }
      if (!measuring) {
        const remove = button(row.insertCell(), "×", () =>
          debugToggle(probing ? "probe" : "breakpoint", entry.graph, entry.id),
        );
        remove.dataset.action = "remove";
        remove.title =
          (probing
            ? t("プローブ解除", "Remove probe")
            : t("ブレークポイント解除", "Remove breakpoint")) +
          " · " +
          location(entry);
        remove.setAttribute("aria-label", remove.title);
      }
    }
  }
  panel.scrollTop = scrollTop;
}

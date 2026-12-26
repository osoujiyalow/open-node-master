// ED-008. Inspect a snapshot; never apply a worker result to another graph.
async function openCycles() {
  function busy() {
    return composing || drag || job || dbg.worker || $("caseFrame") || !$("dashboard").hidden;
  }
  if (busy() || $("cycleDialog") || document.querySelector("dialog[open]")) return;
  setCycleWires([]);
  const owner = project, snapshot = str(project);
  const request = new AbortController();
  const dialog = el(document.body, "dialog");
  dialog.id = "cycleDialog";
  dialog.setAttribute("aria-labelledby", "cycleTitle");
  const header = el(dialog, "div", undefined, "cycleHeader");
  el(header, "h2", t("循環経路", "Cycle paths")).id = "cycleTitle";
  button(header, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "cycleClose";
  el(dialog, "p", t("循環のある各グラフから1経路を表示します。番号は接続先の入力または先行ノードの位置です。",
    "One path per cyclic graph. Slot numbers start at 1 in the target’s inputs or run-after list."));
  const error = el(dialog, "p");
  error.id = "cycleError";
  error.setAttribute("role", "alert");
  const pager = el(dialog, "div", undefined, "cyclePager");
  const prev = button(pager, t("前へ", "Previous"), () => draw(start - size));
  prev.id = "cyclePrev";
  const status = el(pager, "span", t("確認中…", "Checking…"));
  status.id = "cycleStatus";
  status.setAttribute("role", "status");
  const next = button(pager, t("次へ", "Next"), () => draw(start + size));
  next.id = "cycleNext";
  prev.disabled = next.disabled = true;
  const table = el(dialog, "table", undefined, "cycleTable");
  table.setAttribute("aria-labelledby", "cycleTitle");
  const head = el(el(table, "thead"), "tr");
  for (const title of [t("グラフ・版", "Graph and version"), t("接続元", "Source"),
    t("接続先", "Target"), t("種類・番号", "Kind and slot"), t("移動", "Navigate")])
    el(head, "th", title).scope = "col";
  const body = el(table, "tbody");
  body.id = "cycleRows";
  const size = 100;
  let rows = [], start = 0;
  const stale = t("グラフが変更されました。閉じて再度確認してください。",
    "The graph changed. Close and check again.");
  function current() {
    return dialog.open && dialog.isConnected && !request.signal.aborted;
  }
  function unchanged() {
    if (owner === project && str(project) === snapshot) return true;
    setCycleWires([]);
    error.textContent = stale;
    status.textContent = "";
    prev.disabled = next.disabled = true;
    body.replaceChildren();
    return false;
  }
  function jump(graph, edge) {
    if (!current() || busy() || !unchanged()) return;
    const matches = graph === null ? [project] : defs().filter(d => same(d, graph));
    const targets = matches.length === 1 ? matches[0].graph.nodes.filter(n => n.id === edge.target) : [];
    const links = edge.kind === "input" ? targets[0]?.inputs : targets[0]?.after;
    if (targets.length !== 1 || links?.[edge.index] !== edge.source) {
      error.textContent = t("接続先を特定できません。", "Cannot identify the target.");
      return;
    }
    const index = graph === null ? 0 : defs().indexOf(matches[0]) + 1;
    dialog.close();
    treeOpen(index, targets[0]);
  }
  function draw(offset) {
    if (!current() || composing || offset < 0 || offset >= rows.length) return;
    start = offset;
    const end = Math.min(start + size, rows.length);
    prev.disabled = !start;
    next.disabled = end === rows.length;
    status.textContent = (start + 1) + "–" + end + " / " + rows.length + t(" 辺", " edges");
    body.replaceChildren();
    for (let i = start; i < end; i++) {
      const {graph, edge} = rows[i];
      const row = el(body, "tr");
      el(row, "td", graph === null ? t("メイン", "Main") : graph.id + " @" + graph.version);
      el(row, "td", edge.source);
      el(row, "td", edge.target);
      el(row, "td", (edge.kind === "input" ? t("入力 ", "Input ") : t("先行 ", "Run after ")) + (edge.index + 1));
      button(el(row, "td"), t("接続先へ", "Go to target"), () => {
        if (row.parentNode === body) jump(graph, edge);
      });
    }
    dialog.scrollTop = 0;
  }
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { request.abort(); dialog.remove(); };
  dialog.showModal();
  try {
    const paths = await requestDocument(new TextEncoder().encode(snapshot).buffer,
      {cycles:true}, request.signal);
    if (!current() || !unchanged()) return;
    setCycleWires(paths);
    rows = paths.flatMap(({graph, edges}) => edges.map(edge => ({graph, edge})));
    if (rows.length) draw(0);
    else status.textContent = t("各グラフの入力と順序指定に循環はありません。", "No cycles in input or ordering edges within graphs.");
  } catch (e) {
    if (!current() || !unchanged()) return;
    status.textContent = "";
    error.textContent = e.message;
  }
}

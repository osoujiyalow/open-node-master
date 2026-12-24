// DBG-011. Take a snapshot so a late step cannot rewrite the displayed page.
// Imported traces remain local to this dialog and never enter debug state.
function openCalls() {
  if (composing || $("callsDialog") || document.querySelector("dialog[open]")) return;
  const snapshot = clone(dbg.calls || []);
  const truncated = !!dbg.callsTruncated;
  const active = dbg.worker && !truncated ? dbg.state : null;
  const dialog = el(document.body, "dialog");
  dialog.id = "callsDialog";
  dialog.setAttribute("aria-labelledby", "callsTitle");
  const header = el(dialog, "div", undefined, "callsHeader");
  el(header, "h2", t("呼び出し履歴", "Call history")).id = "callsTitle";
  button(header, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
  const tools = el(dialog, "div", undefined, "callsTools");
  const file = el(el(tools, "label", t("記録を開く（JSON）", "Open events (JSON)")), "input");
  file.id = "callsFile";
  file.type = "file";
  file.accept = ".json,application/json";
  const restore = button(tools, t("デバッグ履歴に戻る", "Show debugger snapshot"), () => {
    cancelRequest();
    error.textContent = "";
    show(snapshot, null);
  });
  restore.id = "callsRestore";
  const source = el(dialog, "p");
  source.id = "callsSource";
  source.setAttribute("role", "status");
  const error = el(dialog, "p");
  error.id = "callsError";
  error.setAttribute("role", "alert");
  const warning = el(dialog, "p", t("記録上限に達しました。一部の呼び出しや終了状態が欠けている可能性があります。",
    "Trace limit reached. Some calls or end states may be missing."));
  warning.id = "callsTruncated";
  el(dialog, "p", t("開始順に表示します。— は記録なし、? は参照先の開始記録が不明です。",
    "In start order. — means no recorded ID. ? indicates a missing start event for that ID."));
  const pager = el(dialog, "div", undefined, "callsPager");
  const prev = button(pager, t("前へ", "Previous"), () => { if (page > 0) draw(page - 1); });
  prev.id = "callsPrev";
  const label = el(pager, "span");
  label.id = "callsPage";
  label.setAttribute("aria-live", "polite");
  const next = button(pager, t("次へ", "Next"), () => {
    if ((page + 1) * size < rows.length) draw(page + 1);
  });
  next.id = "callsNext";
  const table = el(dialog, "table", undefined, "callsTable");
  table.setAttribute("aria-labelledby", "callsTitle");
  const tr = el(el(table, "thead"), "tr");
  for (const title of ["ID", t("グラフ・版", "Graph and version"), t("同期親", "Parent"),
    t("非同期起動元", "Async origin"), t("状態", "State")])
    el(tr, "th", title).scope = "col";
  const body = el(table, "tbody");
  body.id = "callsRows";

  const size = 100;
  let rows, page, request;
  function state(status) {
    switch (status) {
      case "succeeded": return t("成功", "Succeeded");
      case "failed": return t("失敗", "Failed");
      case "cancelled": return t("取消", "Cancelled");
      case null:
        if (rows === snapshot && active === "running") return t("実行中", "Running");
        if (rows === snapshot && active === "paused") return t("一時停止", "Paused");
    }
    return t("未完了", "Incomplete");
  }
  function draw(index) {
    page = index;
    const first = page * size, end = Math.min(rows.length, first + size);
    prev.disabled = !page;
    next.disabled = end >= rows.length;
    label.textContent = rows.length
      ? (first + 1) + "–" + end + " / " + rows.length
      : t("記録なし", "No calls recorded");
    body.replaceChildren();
    for (const row of rows.slice(first, end)) {
      // Imported IDs are decimal strings and may exceed Number.MAX_SAFE_INTEGER.
      const line = el(body, "tr");
      line.dataset.callId = row.id;
      const graph = row.graph ? row.graph.id + " @" + row.graph.version : rows === snapshot ? t("メイン", "Main") : t("指定なし", "Unspecified");
      for (const value of [row.id, graph, row.parent ?? "—", row.origin ?? "—", state(row.status)])
        el(line, "td", String(value));
    }
  }
  function show(records, name) {
    rows = records;
    warning.hidden = rows !== snapshot || !truncated;
    source.textContent = name === null ? t("開いた時点のデバッグ履歴", "Debugger snapshot at open") :
      t("読み込んだ記録 · ", "Imported events · ") + name;
    draw(0);
  }
  function cancelRequest() {
    request?.abort();
    request = null;
    dialog.removeAttribute("aria-busy");
  }
  file.onchange = async () => {
    const selected = file.files[0];
    if (!selected || composing || !dialog.open) return;
    file.value = "";
    cancelRequest();
    const current = request = new AbortController();
    const stale = () => !dialog.open || current !== request;
    dialog.setAttribute("aria-busy", "true");
    error.textContent = "";
    try {
      if (selected.size > 8388608) throw Error("> 8 MiB");
      const input = await selected.arrayBuffer();
      if (stale()) return;
      const data = await requestDocument(input, {callHistory:true}, current.signal);
      if (stale()) return;
      if (!Array.isArray(data.rows)) throw Error(t("記録を読み込めません。", "Invalid call history."));
      show(data.rows, selected.name);
    } catch (e) {
      if (!stale()) error.textContent = selected.name + t(" を開けません。表示は変更していません。", " could not be opened. Previous view retained. ") + e.message;
    } finally {
      if (request === current) cancelRequest();
    }
  };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { cancelRequest(); dialog.remove(); };
  show(snapshot, null);
  dialog.showModal();
}

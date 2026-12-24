// Compare against the document at dialog open. Transfer a fresh copy on each
// request: the worker can detach its buffers, and the user can choose again.
function openComparison() {
  if (composing || document.querySelector("dialog[open]") || $("compareDialog")) return;
  const owner = project, snapshot = str(owner);
  const limit = 8 * 1024 * 1024, size = 50;
  let request, rows = [], start = 0;
  const dialog = el(document.body, "dialog");
  dialog.id = "compareDialog";
  dialog.setAttribute("aria-labelledby", "compareTitle");
  dialog.setAttribute("aria-describedby", "compareIntro");
  const header = el(dialog, "div", undefined, "compareBar");
  el(header, "h2", t("プロジェクトの比較", "Compare projects")).id = "compareTitle";
  button(header, t("閉じる", "Close"), () => {
    request?.abort();
    dialog.close();
  }).id = "compareClose";
  dialog.onclose = () => {
    request?.abort();
    dialog.remove();
  };
  el(dialog, "p", t("旧版と、この画面を開いた時点のプロジェクトを比較します。現在の内容は変更しません。",
    "Compare an earlier file with the project as it was when this dialog opened. No changes will be made.")).id = "compareIntro";
  const label = el(dialog, "label", t("旧版の .onm ファイル（最大 8 MiB）", "Earlier .onm file (up to 8 MiB)"));
  const input = el(dialog, "input");
  input.type = "file";
  input.accept = ".onm";
  label.htmlFor = input.id = "compareFile";
  const error = el(dialog, "div");
  error.id = "compareError";
  error.setAttribute("role", "alert");
  const summary = el(dialog, "p");
  summary.id = "compareSummary";
  summary.setAttribute("role", "status");
  const list = el(dialog, "ol");
  list.id = "compareRows";
  list.tabIndex = 0;
  const pager = el(dialog, "div", undefined, "compareBar");
  pager.hidden = true;
  const prev = button(pager, t("前へ", "Previous"), () => page(start - size, prev));
  prev.id = "comparePrev";
  const position = el(pager, "span");
  position.id = "comparePage";
  position.setAttribute("aria-live", "polite");
  const next = button(pager, t("次へ", "Next"), () => page(start + size, next));
  next.id = "compareNext";
  const changes = {added:t("追加", "Added"), removed:t("削除", "Removed"), modified:t("変更", "Modified")};
  const fields = {op:t("演算・設定", "Operation"), inputs:t("入力", "Inputs"),
    after:t("実行順序", "Prerequisites"), label:t("ラベル", "Label")};
  function clip(value) {
    return value.length <= 200 ? value : value.slice(0, 120).replace(/[\uD800-\uDBFF]$/, "") + "…" + value.slice(-79).replace(/^[\uDC00-\uDFFF]/, "");
  }
  // Bound the preview even for large layout extensions.
  function preview(value) {
    let remaining = 32;
    function part(v) {
      if (typeof v === "string") return str(clip(v));
      if (!v || typeof v !== "object") return str(v);
      const array = Array.isArray(v), pieces = [];
      for (const key in v) {
        if (!Object.hasOwn(v, key)) continue;
        if (--remaining < 0) { pieces.push("…"); break; }
        pieces.push((array ? "" : str(clip(key)) + ":") + part(v[key]));
      }
      return (array ? "[" : "{") + pieces.join(",") + (array ? "]" : "}");
    }
    return clip(part(value));
  }
  function page(offset, trigger) {
    start = offset;
    list.replaceChildren();
    list.start = start + 1;
    for (const {group, node, layout, ports} of rows.slice(start, start + size)) {
      const item = el(list, "li");
      const change = (layout || node || group).change;
      item.dataset.kind = layout ? "layout" : "semantic";
      item.dataset.change = change;
      el(item, "b", (layout ? t("配置", "Layout") : t("処理", "Graph")) + " · " + changes[change]);
      if (layout) {
        el(item, "strong", layout.path.map(clip).join(" › "));
        const old = change === "added" ? "—" : preview(layout.before);
        const current = change === "removed" ? "—" : preview(layout.after);
        el(item, "code", old + " → " + current);
      } else {
        const graph = group.graph ? clip(group.graph.id) + " @" + group.graph.version : t("メイン", "Main");
        el(item, "strong", graph + (node ? " › " + clip(node.id) : ""));
        const detail = node ? node.fields.map(field => fields[field] || field) : [];
        if (ports) detail.push(t("入出力端子", "Graph ports"));
        if (detail.length) el(item, "small", detail.join(" · "));
      }
    }
    list.scrollTop = 0;
    pager.hidden = rows.length <= size;
    prev.disabled = !start;
    next.disabled = start + size >= rows.length;
    position.textContent = (start + 1) + "–" + Math.min(start + size, rows.length) + " / " + rows.length;
    if (trigger?.disabled) (trigger === next ? prev : next).focus();
  }
  function display({semantic, layout}) {
    let count = 0;
    for (const group of semantic) {
      if (group.ports || !group.nodes.length) rows.push({group, ports:group.ports});
      group.nodes.forEach(node => rows.push({group, node}));
      count += group.nodes.length;
    }
    for (const entry of layout) rows.push({layout:entry});
    summary.textContent = (rows.length ? "" : t("差分はありません。", "No differences. ")) +
      t("グラフ ", "Graphs ") + semantic.length + t(" · ノード ", " · Nodes ") + count +
      t(" · 配置 ", " · Layout ") + layout.length;
    if (rows.length) page(0);
  }
  input.onchange = async () => {
    request?.abort();
    request = new AbortController();
    const {signal} = request;
    const active = () => !signal.aborted && dialog.open && dialog.isConnected;
    rows = [];
    list.replaceChildren();
    pager.hidden = true;
    error.textContent = summary.textContent = "";
    const file = input.files[0];
    if (!file) return;
    summary.textContent = t("比較中…", "Comparing…");
    try {
      const tooBig = t("各ファイルの上限は 8 MiB です。", "Each file is limited to 8 MiB.");
      if (file.size > limit || snapshot.length > limit) throw Error(tooBig);
      const current = new TextEncoder().encode(snapshot).buffer;
      if (current.byteLength > limit) throw Error(tooBig);
      const old = await file.arrayBuffer();
      if (!active()) return;
      if (old.byteLength > limit) throw Error(tooBig);
      const result = await compareDocuments(old, current, signal);
      if (!active()) return;
      if (project !== owner || str(project) !== snapshot)
        throw Error(t("編集中の内容が変わりました。比較画面を開き直してください。",
          "The project changed. Reopen the comparison."));
      display(result);
    } catch (e) {
      if (!active()) return;
      summary.textContent = "";
      error.textContent = e.message || String(e);
    }
  };
  dialog.showModal();
  input.focus();
}

// One length prefix keeps both projects byte-exact across the worker boundary.
function compareDocuments(oldBytes, newBytes, signal) {
  signal.throwIfAborted();
  if (oldBytes.byteLength > 8388608 || newBytes.byteLength > 8388608)
    throw Error("> 8 MiB");
  const bytes = new Uint8Array(4 + oldBytes.byteLength + newBytes.byteLength);
  new DataView(bytes.buffer).setUint32(0, oldBytes.byteLength, true);
  bytes.set(new Uint8Array(oldBytes), 4);
  bytes.set(new Uint8Array(newBytes), 4 + oldBytes.byteLength);
  return requestDocument(bytes.buffer, {compare:true}, signal);
}

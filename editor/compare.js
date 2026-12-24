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
  const normalIntro = t("旧版と、この画面を開いた時点のプロジェクトを比較します。現在の内容は変更しません。",
    "Compare an earlier file with the project as it was when this dialog opened. No changes will be made.");
  const intro = el(dialog, "p", normalIntro);
  intro.id = "compareIntro";
  const toggle = el(dialog, "label", undefined, "compareToggle");
  const mode = el(toggle, "input");
  mode.type = "checkbox";
  mode.id = "conflictMode";
  el(toggle, "span", t("3 版の競合を確認", "Check for three-way conflicts"));
  const label = el(dialog, "label", t("旧版の .onm ファイル（最大 8 MiB）", "Earlier .onm file (up to 8 MiB)"));
  const input = el(dialog, "input");
  input.type = "file";
  input.accept = ".onm";
  label.htmlFor = input.id = "compareFile";
  const oldLabel = label.textContent;
  const extra = el(dialog, "div", undefined, "compareExternal");
  extra.hidden = true;
  const externalLabel = el(extra, "label", t("外部版の .onm ファイル（最大 8 MiB）", "External .onm file (up to 8 MiB)"));
  const external = el(extra, "input");
  external.type = "file";
  external.accept = ".onm";
  externalLabel.htmlFor = external.id = "externalFile";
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
    after:t("実行順序", "Prerequisites"), label:t("ラベル", "Label"),
    graph:t("グラフ全体", "Whole graph"), node:t("ノード全体", "Whole node"),
    output:t("主出力", "Main output"), exports:t("追加出力", "Exports"), stop:t("停止条件", "Stop condition")};
  const kinds = {edit:t("編集競合", "Edit conflict"), reference:t("参照競合", "Reference conflict"),
    layout:t("配置競合", "Layout conflict")};
  const sources = {base:t("基準版", "Base"), local:t("手元版", "Local"), external:t("外部版", "External")};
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
  function conflictRow(item, row) {
    item.dataset.kind = row.kind;
    el(item, "b", kinds[row.kind]);
    if (row.kind === "layout") {
      el(item, "strong", row.path.map(clip).join(" › "));
      return;
    }
    const graph = row.graph ? clip(row.graph.id) + " @" + row.graph.version : t("メイン", "Main");
    el(item, "strong", graph + (row.node ? " › " + clip(row.node) : ""));
    if (row.kind === "reference") {
      el(item, "small", sources[row.source] + t(" · subgraphs の候補番号（0 始まり）", " · Candidate indices in subgraphs (zero-based) ") +
        row.candidates.join(", "));
    } else {
      el(item, "small", fields[row.field] || row.field);
    }
  }
  function page(offset, trigger) {
    start = offset;
    list.replaceChildren();
    list.start = start + 1;
    for (const row of rows.slice(start, start + size)) {
      const item = el(list, "li");
      if (row.kind) {
        conflictRow(item, row);
        continue;
      }
      const {group, node, layout, ports} = row;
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
  function displayConflicts(conflicts) {
    const count = {edit:0, reference:0, layout:0};
    for (const row of conflicts) count[row.kind]++;
    rows = conflicts;
    summary.textContent = (rows.length ? "" : t("競合はありません。", "No conflicts. ")) +
      t("編集 ", "Edits ") + count.edit + t(" · 参照 ", " · References ") + count.reference +
      t(" · 配置 ", " · Layout ") + count.layout;
    if (rows.length) page(0);
  }
  function reset() {
    request?.abort();
    rows = [];
    list.replaceChildren();
    pager.hidden = true;
    error.textContent = summary.textContent = "";
  }
  mode.onchange = () => {
    reset();
    input.value = external.value = "";
    extra.hidden = !mode.checked;
    intro.textContent = mode.checked ? t(
      "この画面を開いた時点の内容が手元版です。共通の基準版と外部版を選ぶと競合を表示します。自動で統合はしません。",
      "The open project is the local version. Choose the common base and external file to check for conflicts. No changes will be merged.") : normalIntro;
    label.textContent = mode.checked ? t("基準版の .onm ファイル（最大 8 MiB）", "Base .onm file (up to 8 MiB)") : oldLabel;
  };
  input.onchange = external.onchange = async () => {
    reset();
    const three = mode.checked;
    const file = input.files[0], other = three && external.files[0];
    request = new AbortController();
    const {signal} = request;
    const active = () => !signal.aborted && dialog.open && dialog.isConnected && mode.checked === three;
    summary.textContent = t("比較中…", "Comparing…");
    try {
      const tooBig = t("各ファイルの上限は 8 MiB です。", "Each file is limited to 8 MiB.");
      if (file?.size > limit || other?.size > limit || snapshot.length > limit) throw Error(tooBig);
      if (!file || (three && !other)) {
        summary.textContent = three ? (file ? t("外部版を選択してください。", "Choose the external file.")
          : t("基準版を選択してください。", "Choose the base file.")) : "";
        return;
      }
      const current = new TextEncoder().encode(snapshot).buffer;
      if (current.byteLength > limit) throw Error(tooBig);
      const old = await file.arrayBuffer();
      if (!active()) return;
      if (old.byteLength > limit) throw Error(tooBig);
      let result;
      if (three) {
        const incoming = await other.arrayBuffer();
        if (!active()) return;
        if (incoming.byteLength > limit) throw Error(tooBig);
        result = await compareRevisions(old, current, incoming, signal);
      } else {
        result = await compareDocuments(old, current, signal);
      }
      if (!active()) return;
      if (project !== owner || str(project) !== snapshot)
        throw Error(t("編集中の内容が変わりました。比較画面を開き直してください。",
          "The project changed. Reopen the comparison."));
      if (three) displayConflicts(result);
      else display(result);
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

function compareRevisions(base, local, external, signal) {
  signal.throwIfAborted();
  const documents = [base, local, external];
  if (documents.some(doc => doc.byteLength > 8388608)) throw Error("> 8 MiB");
  const bytes = new Uint8Array(8 + base.byteLength + local.byteLength + external.byteLength);
  const header = new DataView(bytes.buffer);
  header.setUint32(0, base.byteLength, true);
  header.setUint32(4, local.byteLength, true);
  let offset = 8;
  for (const document of documents) {
    bytes.set(new Uint8Array(document), offset);
    offset += document.byteLength;
  }
  return requestDocument(bytes.buffer, {conflicts:true}, signal);
}

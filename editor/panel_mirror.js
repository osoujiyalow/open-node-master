// UI-022. The opener renders a read-only view. The popup has no script,
// session controls, or callbacks that can stop the running worker.
function renderMirror(doc, sessionId, bindings, project, result, running) {
  function add(parent, tag, id) {
    const element = doc.createElement(tag);
    if (id) element.id = id;
    parent.append(element);
    return element;
  }
  function setText(element, text) {
    if (element.textContent !== text) element.textContent = text;
  }
  function preview(text) {
    if (text.length <= 512) return text;
    return text.slice(0, 511).replace(/[\uD800-\uDBFF]$/, "") + "…";
  }
  const title = t("出力モニター", "Output monitor");
  doc.documentElement.lang = t("ja", "en");
  doc.title = title + " · ONM";
  if (!doc.getElementById("mirrorGrid")) {
    doc.body.replaceChildren();
    add(doc.head, "style", "mirrorStyle").textContent = `
      * { box-sizing: border-box; }
      body { margin: 0; color: #193651; background: #f2f6fa;
        font: 15px/1.5 system-ui, sans-serif; overflow-wrap: anywhere; }
      header { padding: 18px 22px; background: white; border-bottom: 1px solid #d6e3ef;
        display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; }
      h1 { font-size: 18px; margin: 0; }
      #mirrorState { margin-left: auto; color: #355775; background: #e8f0f7;
        border-radius: 6px; font-weight: 600; padding: 4px 10px; }
      #mirrorState[data-running="true"] { color: #086450; background: #daf5ed; }
      header div, small { color: #526b83; font-size: 13px; }
      #mirrorGrid { display: grid; gap: 14px; padding: 18px;
        grid-auto-rows:clamp(160px,30vh,460px);
        grid-template-columns: repeat(auto-fit,minmax(min(100%,220px),1fr)); }
      .mirrorRow { padding: 16px; min-width: 0; background: white;
        border-radius: 12px; border: 1px solid #dae5ef; }
      h2 { margin: 0; font-size: 15px; }
      output { display: block; margin-top: 9px; color: #114e73;
        font: 600 23px/1.45 monospace; max-height: 10em; overflow: auto;
        unicode-bidi: isolate; white-space: pre-wrap; }
      .mirrorRow[aria-disabled="true"] { background: #fff6f2; border-color: #ebcabf; }
      .mirrorRow[aria-disabled="true"] output { color: #923c27; font: inherit; }
      #mirrorSettings { margin:12px 18px 0; }
      #mirrorSettings summary { cursor:pointer; font-weight:600; }
      #mirrorSettings section { display:flex; flex-wrap:wrap; gap:10px; align-items:end; padding-top:8px; }
      #mirrorSettings label { display:grid; color:#355775; font-size:13px; }
      #mirrorSettings input, #mirrorSettings select, #mirrorSettings button { border:1px solid #adc3d5;
        padding:7px; background:white; border-radius:6px; color:#193651; font:inherit; }
      #mirrorSettings input { width:90px; }
      #mirrorSettings select { max-width:min(220px,75vw); }
      #mirrorSettings button { cursor:pointer; background:#086450; color:white; }
      #mirrorError { color:#923c27; }
      #mirrorEmpty { margin: 0 18px; }
    `;
    const header = add(doc.body, "header");
    add(header, "h1", "mirrorTitle");
    const info = add(header, "div");
    add(info, "span", "mirrorSessionLabel");
    add(info, "code", "mirrorSession");
    add(header, "span", "mirrorState").setAttribute("role", "status");
    add(doc.body, "main", "mirrorGrid");
    add(doc.body, "p", "mirrorEmpty");
  }
  setText(doc.getElementById("mirrorTitle"), title);
  setText(doc.getElementById("mirrorSessionLabel"), t("セッション ", "Session "));
  const session = doc.getElementById("mirrorSession");
  setText(session, String(sessionId));
  session.dataset.session = String(sessionId);
  const state = doc.getElementById("mirrorState");
  state.dataset.running = String(!!running);
  setText(state, running ? t("実行中", "Running") :
    result?.outputs ? t("実行完了", "Completed") : t("待機中", "Idle"));
  const empty = doc.getElementById("mirrorEmpty");
  empty.hidden = bindings.length !== 0;
  setText(empty, t("表示する端子がありません。", "No bound outputs."));

  const terminals = new Map();
  for (const node of project.graph.nodes)
    terminals.set(node.id, terminals.has(node.id) ? null : node);
  const grid = doc.getElementById("mirrorGrid");
  const existing = new Map(Array.from(grid.children, slot => [slot.firstElementChild.dataset.terminal, slot]));
  for (const [index, binding] of bindings.entries()) {
    const id = binding.id;
    const node = terminals.get(id);
    const missing = node?.op !== "display";
    let slot = existing.get(id);
    if (!slot) {
      slot = add(grid, "div");
      slot.className = "mirrorSlot";
      const row = add(slot, "article");
      row.className = "mirrorRow";
      row.dataset.terminal = id;
      add(row, "h2");
      add(row, "small");
      add(row, "output");
    }
    existing.delete(id);
    if (grid.children[index] !== slot) grid.insertBefore(slot, grid.children[index]);
    const row = slot.firstElementChild;
    row.setAttribute("aria-disabled", String(missing));
    const label = (missing ? binding.label : node.label) || binding.label || id;
    const parts = label.split(" / ", 3);
    const caption = preview(parts.length === 2 ? t(...parts) : label);
    const [heading, identifier, output] = row.children;
    setText(heading, caption);
    setText(identifier, caption === id ? "" : preview(id));
    output.setAttribute("aria-label", caption);
    let text = missing ? t("参照切れ", "Missing terminal") : "—";
    if (!missing && result?.outputs && Object.hasOwn(result.outputs, id)) {
      const value = result.outputs[id];
      text = preview(typeof value === "string" ? value || '""' : brief(value));
    }
    setText(output, text);
  }
  for (const slot of existing.values()) slot.remove();
  mirrorLayoutControls(doc,grid);
}

let mirrorView, mirrorSequence = 0;
const mirrorSessions = new WeakMap();
function closePanelMirror() {
  const view = mirrorView;
  mirrorView = undefined;
  try {
    if (view && !view.popup.closed && view.popup.document === view.doc)
      view.popup.close();
  } catch { /* The window navigated away. Do not touch the new page. */ }
}
function syncPanelMirror(refresh = false) {
  const view = mirrorView;
  if (!view) return;
  try {
    if (view.popup.closed || view.popup.document !== view.doc) {
      mirrorView = undefined;
      return;
    }
    if (refresh) {
      // Bind once even in a malformed draft. The renderer marks an ambiguous
      // terminal unavailable until the ID is unique again.
      const outputs = new Map();
      for (const {id,label,op} of project.graph.nodes)
        if (op === "display" && !outputs.has(id)) outputs.set(id,{id,label});
      view.bindings = [...outputs.values()];
    }
    const session = job?.sessionId ?? dbg.worker?.sessionId ?? mirrorSessions.get(result) ?? "—";
    renderMirror(view.doc, session, view.bindings, project, result, !!(job?.sessionId || dbg.worker));
    if (runControlStatus())
      view.doc.getElementById("mirrorState").textContent = runControlStatus();
    else if (dbg.worker && dbg.state === "paused")
      view.doc.getElementById("mirrorState").textContent = t("一時停止中", "Paused");
    if (result?.held?.length)
      view.doc.getElementById("mirrorState").textContent += " · " + heldSummary(result.held);
  } catch {
    // An unavailable monitor must never interrupt a run.
    closePanelMirror();
    notifyProject(t("出力モニターに接続できません。", "Cannot connect to the output monitor."));
  }
}
function openPanelMirror() {
  if (composing) return;
  syncPanelMirror(true);
  if (!mirrorView) {
    const popup = window.open("", "_blank", "popup,width=740,height=530,resizable=yes,scrollbars=yes");
    if (!popup) {
      $("dashError").textContent = t("出力モニターを開くにはポップアップを許可してください。",
        "Allow popups to open the output monitor.");
      return;
    }
    popup.opener = null;
    mirrorView = {popup, doc:popup.document};
    syncPanelMirror(true);
  }
  mirrorView?.popup.focus();
}
window.addEventListener("pagehide", closePanelMirror);

// Rust binds one fresh cast to each promoted port. Match by ID so that
// user-authored casts, including those on other calls, stay out of the preview.
function boundCallChanges(original, updated, callId) {
  const known = new Set(original.graph.nodes.map(n => n.id));
  const nodes = new Map(updated.graph.nodes.map(n => [n.id, n]));
  const call = nodes.get(callId);
  if (!call?.op?.call)
    throw Error(t("呼び出しを選び直してください。", "Reselect the call."));
  const casts = [];
  (call.inputs || []).forEach((id, port) => {
    const node = nodes.get(id);
    if (!known.has(id) && node?.op?.cast) casts.push({node, port});
  });
  return {target:call.op.call, casts};
}

function renderBindPreview(parent, original, updated, callId) {
  const {target, casts} = boundCallChanges(original, updated, callId);
  parent.replaceChildren();
  el(parent, "strong", t("接続先", "Target") + " · " + target.id + " @" + target.version, "bindTarget");
  if (!casts.length) el(parent, "p", t("完全一致（変換なし）", "Exact match (no casts)"));
  for (const {node, port} of casts) {
    const row = el(parent, "div", t("入力 ", "Input ") + (port + 1) + " · " +
      node.inputs[0] + " → " + node.op.cast.dtype + t("（損失なし）", " (lossless)") +
      " · " + node.id, "bindCast");
    row.dataset.node = node.id;
    row.dataset.port = port;
  }
}

// Capture the current main layout before adding a new dependency column.
// The editor calls this while the original project is still active.
function layoutBoundCall(original, updated, callId) {
  const {casts} = boundCallChanges(original, updated, callId);
  if (!casts.length) return;
  if (scope) throw Error(t("メインを開いてください。", "Open the main graph."));
  const raw = positions(), origin = raw.get(callId);
  if (!origin) throw Error(t("呼び出しを選び直してください。", "Reselect the call."));
  const saved = new Map(Object.entries(original.layout.onm3?.main || {}));
  // Extreme saved coordinates can lose even a full node width to rounding.
  const x = Math.abs(origin.x) < 1e12 ? origin.x - 234 : 0;
  let y = Math.abs(origin.y) < 1e12 ? origin.y : 0;
  const occupied = [];
  function avoid(left, top, width, h) {
    if (left + width + 24 > x && left < x + 174 + 24)
      occupied.push({top, bottom:top + h});
  }
  for (const n of original.graph.nodes) {
    const p = raw.get(n.id);
    avoid(p.x, p.y, 174, height(n));
    saved.set(n.id, {...saved.get(n.id), ...p});
  }
  for (const note of annotationItems()) avoid(note.x, note.y, 216, 136);
  occupied.sort((a,b) => a.top - b.top);
  // Sweep down once, regardless of the distance between existing nodes.
  let i = 0;
  for (const {node} of casts) {
    const h = height(node);
    while (i < occupied.length && occupied[i].top < y + h + 32)
      y = Math.max(y, occupied[i++].bottom + 32);
    saved.set(node.id, {...saved.get(node.id), x, y});
    y += h + 40;
  }
  updated.layout = {...updated.layout,
    onm3:{...updated.layout.onm3, main:Object.fromEntries(saved)}};
}

function openBinding(callId) {
  if (scope || composing || document.querySelector("dialog[open]")) return;
  const owner = project, source = str(project), original = clone(project);
  const dialog = el(document.body, "dialog");
  dialog.id = "bindDialog";
  el(dialog, "h2", t("配線型で選択", "Choose by input types")).id = "bindTitle";
  dialog.setAttribute("aria-labelledby", "bindTitle");
  el(dialog, "strong", callId);
  el(dialog, "p", t("候補を選んでください。完全一致を優先し、必要なら損失のない変換を追加します。実行はしません。",
    "Select candidates. Exact matches take priority. Lossless casts are added if needed. No nodes run."));
  const list = el(dialog, "section");
  const choices = defs().map(d => {
    const label = el(list, "label"), box = el(label, "input");
    box.type = "checkbox";
    box.className = "bindCandidate";
    box.dataset.id = d.id;
    box.dataset.version = d.version;
    label.append(d.id + " @" + d.version);
    return {box, key:ref(d)};
  });
  const status = el(dialog, "div"), error = el(dialog, "div");
  status.setAttribute("role", "status");
  error.id = "bindError";
  error.setAttribute("role", "alert");
  const bar = el(dialog, "footer");
  let request, ready;
  function unchanged() {
    if (job || dbg.worker) throw Error(t("実行終了後に操作してください。", "Wait for execution to finish."));
    if (scope || project !== owner || str(project) !== source)
      throw Error(t("変更されています。開き直してください。", "Project changed. Reopen this dialog."));
  }
  function reset() {
    request?.abort();
    request = ready = null;
    status.replaceChildren();
    error.textContent = "";
    apply.disabled = true;
    preview.disabled = !choices.some(x => x.box.checked);
  }
  const preview = button(bar, t("プレビュー", "Preview"), async () => {
    if (composing) return;
    reset();
    const current = request = new AbortController();
    preview.disabled = true;
    status.textContent = t("検証中…", "Checking…");
    try {
      unchanged();
      const candidates = choices.filter(x => x.box.checked).map(x => x.key);
      const input = new TextEncoder().encode(str({call_id:callId, candidates}) + "\n" + source);
      const patch = await requestDocument(input.buffer, {bindImplementation:true}, current.signal);
      if (!dialog.open || request !== current) return;
      unchanged();
      const updated = clone(original);
      const call = updated.graph.nodes.find(n => n.id === callId);
      call.op = patch.op;
      if (patch.casts.length) {
        call.inputs = patch.inputs;
        for (const cast of patch.casts) updated.graph.nodes.push(cast);
        layoutBoundCall(original, updated, callId);
      }
      const encoded = str(updated);
      if (new TextEncoder().encode(encoded).length > 8388608) throw Error("> 8 MiB");
      renderBindPreview(status, original, updated, callId);
      if (source === encoded) el(status,"p",t("変更なし","No change"));
      else {
        ready = updated;
        apply.disabled = false;
      }
    } catch (e) {
      if (!dialog.open || request !== current) return;
      status.replaceChildren();
      error.textContent = e.message;
    } finally {
      if (request === current) preview.disabled = false;
    }
  });
  preview.id = "bindPreview";
  const apply = button(bar, t("適用", "Apply"), () => {
    if (!ready || composing || !dialog.open) return;
    try { unchanged(); }
    catch (e) { reset(); error.textContent = e.message; return; }
    change(() => { project = ready; });
    dialog.close();
  });
  apply.id = "bindApply";
  button(bar,t("閉じる","Close"),() => { if (!composing) dialog.close(); });
  list.onchange = reset;
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { request?.abort(); dialog.remove(); };
  reset();
  dialog.showModal();
}

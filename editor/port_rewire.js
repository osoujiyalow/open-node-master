// SUB-002. A display label is never a wire endpoint. Translate the positional
// input list through stable parameter IDs without mutating the current call.
function planPortRewire(call, target) {
  function parameters(key) {
    const d = lookup(key);
    if (!d || defs().filter(other => same(other, key)).length !== 1)
      throw Error(t("定義の ID と版を一意に特定できません。", "Cannot resolve a unique definition and version."));
    const ports = new Map();
    for (const [i, n] of params(d).entries()) {
      const p = n.op.param;
      if (!n.id.trim() || ports.has(n.id) || p.index !== i || p.ty == null)
        throw Error(t("入力端子の ID・番号・型を確認してください。", "Check input IDs, indices and types.") + " " + n.id);
      ports.set(n.id, p);
    }
    return ports;
  }
  function equalType(a, b) {
    if (a === b) return true;
    if (!a || !b || typeof a !== "object" || typeof b !== "object" ||
        Array.isArray(a) !== Array.isArray(b)) return false;
    const keys = Object.keys(a);
    return keys.length === Object.keys(b).length &&
      keys.every(k => Object.hasOwn(b, k) && equalType(a[k], b[k]));
  }
  const before = parameters(call.op.call), after = parameters(target);
  const wires = call.inputs || [];
  if (wires.length > before.size || wires.some(id => !id))
    throw Error(t("元の配線に空きや余分な入力があります。", "The original wiring has gaps or extra inputs."));
  const inputs = [], rows = [];
  for (const id of before.keys())
    if (!after.has(id))
      throw Error(t("変更先に入力端子がありません。", "Input missing on the target.") + " " + id);
  for (const [id, next] of after) {
    const old = before.get(id);
    if (!old)
      throw Error(t("変更元に入力端子がありません。", "Input missing on the original definition.") + " " + id);
    if (!equalType(old.ty, next.ty))
      throw Error(t("入力端子の型が異なります。", "Input types differ.") + " " + id);
    const from = old.index, to = next.index, source = wires[from] ?? null;
    if (source === null) {
      if (old.default == null || next.default == null)
        throw Error(t("必須入力が未接続です。", "Required input is disconnected.") + " " + id);
    } else {
      if (inputs.length !== to)
        throw Error(t("既定値を使う入力は末尾にまとめてください。", "Defaulted inputs must be trailing.") + " " + id);
      inputs.push(source);
    }
    rows.push({id, from, to, source});
  }
  return {inputs, rows};
}

// Called inside change(). Capture every old route before moving any, including
// swaps where both pins use the same source and only one route has bends.
function applyPortRewire(call, plan) {
  const routes = project.layout.wireRoutes?.[layoutKey()];
  if (routes && typeof routes === "object") {
    const moves = [];
    for (const {source, from, to} of plan.rows) {
      if (source === null || from === to) continue;
      const old = str([source, call.id, from]), next = str([source, call.id, to]);
      moves.push({old, next, exists:Object.hasOwn(routes, old), data:routes[old]});
    }
    for (const {old} of moves) delete routes[old];
    for (const {next, exists, data} of moves) {
      if (exists) routes[next] = data;
      else delete routes[next];
    }
  }
  call.inputs = plan.inputs.slice();
}

async function openPortRewire(call, target, pending) {
  if (composing || !target || document.querySelector("dialog[open]")) return;
  const owner = project, source = str(project), index = scope;
  const dialog = el(document.body, "dialog");
  dialog.id = "rewireDialog";
  el(dialog, "h2", t("入力端子IDでつなぎ替え", "Reconnect by input ID")).id = "rewireTitle";
  dialog.setAttribute("aria-labelledby", "rewireTitle");
  const title = key => key.id + " @" + key.version;
  el(dialog, "strong", title(call.op.call) + " → " + title(target));
  el(dialog, "p", t("入力IDに合わせて配線を移します。通常の「適用」は入力番号を維持します。",
    "Move wires by input ID. Ordinary Apply keeps input positions."));
  const list = el(dialog, "div");
  list.id = "rewirePreview";
  const status = el(dialog, "p", t("検証中…", "Checking…"));
  status.setAttribute("role", "status");
  const error = el(dialog, "div");
  error.id = "rewireError";
  error.setAttribute("role","alert");
  const controller = new AbortController();
  function unchanged() {
    if (project !== owner || scope !== index || str(project) !== source || node(call.id) !== call)
      throw Error(t("文書が変わりました。開き直してください。", "Document changed. Reopen this dialog."));
    if (job || dbg.worker) throw Error(t("実行終了後に操作してください。", "Wait for execution to finish."));
  }
  let plan;
  const apply = button(dialog, t("つなぎ替える", "Reconnect"), () => {
    if (!dialog.open || composing || !plan) return;
    try { unchanged(); }
    catch (e) { error.textContent = e.message; apply.disabled = true; return; }
    change(() => {
      applyPortRewire(call, plan);
      call.op = {call: ref(target)};
    });
    dialog.close();
  }, "primary");
  apply.id = "rewireApply";
  apply.disabled = true;
  button(dialog, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { controller.abort(); dialog.remove(); };
  dialog.showModal();
  try {
    unchanged();
    if (pending)
      throw Error(t("ラベルか先行ノードに未適用の編集があります。元の呼び出し先で先に適用してください。",
        "Apply pending label or dependency edits to the original target first."));
    if (same(call.op.call, target))
      throw Error(t("別の呼び出し先を選んでください。", "Choose a different target."));
    plan = planPortRewire(call, target);
    const ports = params(target);
    const original = lookup(call.op.call);
    if (original.output !== target.output)
      el(list, "strong", t("主出力IDも変わります。", "Primary output ID also changes. ") + original.output + " → " + target.output);
    for (const {id, from, to, source} of plan.rows) {
      const fallback = () => t("変更先の既定値 ", "Target default ") + str(ports[to].op.param.default);
      el(list, "div", "#" + (from+1) + " → #" + (to+1) + " · " + id + " ← " + (source ?? fallback()));
    }
    const draft = clone(owner);
    const graph = index ? draft.subgraphs[index-1].graph : draft.graph;
    const next = graph.nodes.find(n => n.id === call.id);
    next.inputs = plan.inputs;
    next.op = {call: ref(target)};
    const check = await requestDocument(new TextEncoder().encode(str(draft)).buffer, undefined, controller.signal);
    if (!dialog.open) return;
    unchanged();
    if (check.issue) throw Error(check.issue);
    status.textContent = t("配線を検証しました。", "Wiring validated.");
    apply.disabled = false;
  } catch (e) {
    status.textContent = "";
    error.textContent = e.message;
  }
}

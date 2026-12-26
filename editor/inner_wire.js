// Recheck on every mutation. A parent can become shared after rendering.
function canEditInnerLoop(loop, body) {
  return loopExpanded(loop) && ownsLoopBody(loop, body);
}

function canEditRegionBody(owner, body) {
  if (isBranch(op(owner)) || owner.op.sequence)
    return !job && !dbg.worker && displayedRegionBody(owner) === body &&
      exclusivelyOwnsRegion(owner, body);
  return canEditInnerLoop(owner, body);
}

// Validate only the source's dependency cone. Other unfinished nodes should
// not prevent wiring two nodes together in a draft.
function innerWireSourceType(body, byId, source, child) {
  const visiting = new Set(), done = new Set();
  const invalid = () => Error(t("接続元の入力と型を確認してください。",
    "Check the source inputs and types."));
  function visit(n) {
    if (!n) throw invalid();
    if (n === child || visiting.has(n))
      throw Error(t("自己接続や循環する配線は作れません。",
        "Cannot connect a node to itself or create a cycle."));
    if (done.has(n)) return;
    visiting.add(n);
    for (const id of [...(n.inputs || []), ...(n.after || [])]) visit(byId.get(id));
    visiting.delete(n);
    done.add(n);
  }
  visit(source);

  // Order dependencies participate in cycle checks, not operand typing.
  const values = new Set([source]);
  for (const n of values)
    for (const id of n.inputs || []) values.add(byId.get(id));
  const types = new Map();
  const args = params(body);
  for (const n of done) {
    if (!values.has(n)) continue;
    const inputs = n.inputs || [];
    if (op(n) === "param") {
      const i = n.op.param.index;
      if (inputs.length || !Number.isInteger(i) || args[i] !== n ||
          args[i - 1]?.op.param.index === i || args[i + 1]?.op.param.index === i)
        throw invalid();
    } else if (op(n) === "constant") {
      const value = n.op.constant;
      if (inputs.length) throw invalid();
      if (value?.dtype === "f64" && typeof value.value === "string")
        numericLiteral("f64", value.value);
      else if (!Number.isFinite(value) && typeof value !== "boolean" &&
          typeof value !== "string" && !(Array.isArray(value) && value.every(Number.isFinite)))
        throw invalid();
    } else {
      const expected = loopTargetTypes(n);
      if (!expected || inputs.length !== expected.length ||
          expected.some((ty, i) => types.get(byId.get(inputs[i])) !== ty))
        throw invalid();
    }
    // In particular, greater can infer Bool even with missing inputs. Check
    // arity and operands above before consulting the shared result inference.
    const ty = typeOf(body, n.id, types);
    if (!["number", "bool", "text", "array"].includes(ty)) throw invalid();
  }
  return types.get(source);
}

function checkInnerTarget(loop, body, child) {
  if (wire || composing || drag)
    throw Error(t("親画面の配線、文字入力、ドラッグを終了してください。",
      "Finish parent wiring, text composition and dragging first."));
  if (!child || !canEditRegionBody(loop, body))
    throw Error(t("共有されていない枠を展開し直してください。",
      "Expand an unshared region again."));
  const list = body.graph.nodes;
  const byId = new Map(list.map(n => [n.id, n]));
  if (new Set(nodes().map(n => n.id)).size !== nodes().length || byId.size !== list.length ||
      !child.id || byId.get(child.id) !== child)
    throw Error(t("接続元と接続先の ID を確認し、選択し直してください。",
      "Check the source and target IDs and select both nodes again."));

  return byId;
}

function checkInnerEndpoints(loop, body, source, child) {
  const byId = checkInnerTarget(loop, body, child);
  if (!source?.id || byId.get(source.id) !== source)
    throw Error(t("接続元を選び直してください。", "Select the source again."));
  return byId;
}

function planInnerWire(loop, body, source, child, index) {
  const byId = checkInnerEndpoints(loop, body, source, child);
  const list = body.graph.nodes;
  const links = list.reduce((sum, n) =>
    sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  const limit = () => Error(t("ノード数または配線数の上限を超えます。",
    "The node or wiring limit would be exceeded."));
  if (list.length > 1024 || links > 4096) throw limit();
  const ty = innerWireSourceType(body, byId, source, child);
  const inputs = loopTargetInputs(body, {child, index}, ty, source.id);
  if (links + inputs.length - (child.inputs?.length || 0) > 4096) throw limit();

  const next = list.map(n => n === child ? {...n, inputs} : n);
  const updated = {...body, graph:{...body.graph, nodes:next}};
  return {inputs, next, updated};
}

function connectInnerWire(loop, body, source, child, index) {
  const {inputs, next, updated} = planInnerWire(loop, body, source, child, index);
  const candidate = {...project, subgraphs:defs().map(d => d === body ? updated : d)};
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  applyInnerInputs(loop, body, child, inputs, next);
  focusInnerTarget(loop, body, child);
}

// Redraw removes the active pin. Do not let Delete reach the parent selection.
function focusInnerTarget(owner, body, child) {
  if (displayedRegionBody(owner) !== body || !body.graph.nodes.includes(child)) return;
  const next = [...$("nodes").querySelectorAll(".loopBodyNode,.branchBodyNode")]
    .find(b => b.dataset.bodyId === child.id && b.closest("[data-id]")?.dataset.id === owner.id);
  next?.focus({preventScroll:true});
}

function applyInnerInputs(owner, body, child, inputs, next) {
  changeRegionBody(owner, body, next, () => { child.inputs = inputs; });
}

function changeRegionBody(owner, body, next, update, refit = true) {
  if (isBranch(op(owner)) || owner.op.sequence) {
    const view = $("nodes").querySelector(".branchStage");
    const scroll = view && [view.scrollLeft, view.scrollTop];
    change(update);
    if (scroll && displayedRegionBody(owner) === body)
      $("nodes").querySelector(".branchStage")?.scrollTo(...scroll);
    return;
  }
  const diagram = measureLoopDiagram(next);
  change(() => {
    update();
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  if (refit) fit();
}

// Match both endpoints and the input index. The same output can feed both
// operands, and an old gesture must never disconnect a replacement wire.
function disconnectInnerWire(loop, body, child, targetId, {id, source, index}) {
  const byId = checkInnerTarget(loop, body, child);
  const list = body.graph.nodes;
  const pins = loopTargetTypes(child);
  if (!pins || !Number.isInteger(index) || index < 0 || index >= pins.length ||
      !Array.isArray(child.inputs) || child.inputs.length > pins.length ||
      job || dbg.worker || child.id !== targetId || !id || child.inputs[index] !== id ||
      // If a missing source has been restored, the old action is stale too.
      byId.get(id) !== source)
    throw Error(t("解除する配線を選び直してください。", "Select the wire to disconnect again."));

  // Keep the other operand on its existing pin, even if the draft is not
  // type-correct yet. Removing a wire cannot increase any size limit.
  const inputs = child.inputs.slice();
  inputs[index] = "";
  while (inputs.at(-1) === "") inputs.pop();
  applyInnerInputs(loop, body, child, inputs, list.map(n => n === child ? {...n, inputs} : n));
}

function openInnerWireDialog(event, block, loop, body, child) {
  event.preventDefault();
  event.stopPropagation();
  if (composing || event.isComposing || event.keyCode === 229 || drag || wire ||
      job || dbg.worker || !block.isConnected || !canEditRegionBody(loop, body) ||
      document.querySelector("dialog[open]")) return;
  const targetId = child.id;
  const byId = new Map(body.graph.nodes.map(n => [n.id, n]));
  const connections = child.inputs.map((id, index) => ({
    id, index, source:byId.get(id),
  })).filter(({id}) => id);
  if (!connections.length) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "innerWireDialog";
  dialog.setAttribute("aria-labelledby", "innerWireTitle");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", t("解除する入力を選択", "Choose an input to disconnect")).id = "innerWireTitle";
  el(dialog, "p", loop.id + " › " + body.id + " @" + body.version + " › " + child.id);
  // Keep broken drafts repairable. Warn before detaching a valid source
  // that the compact editor cannot offer as a replacement.
  if (connections.some(({source, id}) => {
    if (!source) return false;
    try {
      return !["number", "bool", "text", "array"].includes(typeOf(body, id)) ||
        (!loopTargetTypes(source) && !["constant", "param"].includes(op(source)));
    } catch { return false; }
  })) {
    el(dialog, "p", t("枠内で再接続できない入力があります。元に戻すか、定義を開いて配線してください。",
      "Some inputs cannot be reconnected here. Use Undo or open the definition to rewire."))
      .id = "innerWireNotice";
    dialog.setAttribute("aria-describedby", "innerWireNotice");
  }
  for (const connection of connections) {
    const {source, id, index} = connection;
    const label = t("入力 ", "Input ") + (index + 1) + " ← " + id +
      (source ? "" : t("（接続元が見つかりません）", " (Missing source)"));
    const choice = button(dialog, label, () => {
      if (!dialog.open || composing || !block.isConnected) return;
      try {
        disconnectInnerWire(loop, body, child, targetId, connection);
        dialog.close();
        focusInnerTarget(loop, body, child);
      } catch (error) {
        alert.textContent = error.message;
      }
    });
    choice.dataset.index = index;
  }
  const alert = el(dialog, "div");
  alert.setAttribute("role", "alert");
  const cancel = button(dialog, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  });
  cancel.id = "innerWireCancel";
  dialog.showModal();
  cancel.focus();
}

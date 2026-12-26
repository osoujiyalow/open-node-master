function loopBodyUses(body) {
  let uses = 0;
  for (const graph of [project, ...defs()]) {
    for (const {op: operation} of graph.graph.nodes) {
      for (const ref of graphTargets(operation))
        if (same(body, ref)) uses++;
    }
  }
  return uses;
}

// Changing a body signature is safe only when this loop owns the sole use.
// Count each step separately: a sequence can refer to a body more than once.
function fixedLoopBody(loop) {
  const kind = loop && op(loop);
  if (!loopExpanded(loop) || node(loop.id) !== loop ||
      !["for_loop", "while_loop"].includes(kind))
    throw Error(t("入力を追加するループを展開してください。", "Expand the target loop first."));
  const target = loop.op[kind].body;
  const body = target && libraryIndex(defs()).get(libraryKey(target));
  if (!body || body === current())
    throw Error(t("ループ本体の参照先を確認してください。", "Check the loop body reference."));
  if (!ownsLoopBody(loop, body))
    throw Error(t("共有されているループ本体には入力を追加できません。",
      "Cannot add an input to a shared loop body."));
  return body;
}

function fixedLoopSource(loop, sourceId, byId) {
  const source = byId.get(sourceId);
  if (!source || !sourceId)
    throw Error(t("親グラフの出力を選択してください。", "Choose an output in the parent graph."));
  if (loop.inputs.includes(sourceId))
    throw Error(t("この出力は既にループに接続されています。", "This output is already connected to the loop."));

  // Walk only the proposed source's dependencies, including order wires.
  // A disconnected draft elsewhere should not prevent this edit.
  const seen = new Set(), visiting = new Set();
  function visit(n) {
    if (n === loop || visiting.has(n))
      throw Error(t("ループ自身や後続の処理からは配線できません。",
        "Cannot wire from the loop itself or a downstream operation."));
    if (seen.has(n)) return;
    if (!n) throw Error(t("入力が未接続です。", "An input is unwired."));
    visiting.add(n);
    for (const id of [...(n.inputs || []), ...(n.after || [])]) visit(byId.get(id));
    visiting.delete(n);
    seen.add(n);
  }
  visit(source);
  const invalid = () => Error(t("入力の型と配線を確認してください。",
    "Check the input type and wiring."));
  const types = new Map();
  for (const n of seen) {
    const k = op(n), length = n.inputs?.length || 0;
    // The palette includes a spare pin for variadic inputs and an optional
    // base for Log. A call can omit trailing arguments with defaults.
    if (!items.has(k)) throw invalid();
    if (k === "call") {
      const d = lookup(n.op.call);
      if (!d || length > params(d).length ||
          params(d).slice(length).some(p => !Object.hasOwn(p.op.param, "default")))
        throw invalid();
    } else if (k !== "array" && !hasListPins(k) && !(k === "log" && length === 1) &&
               length !== count(n)) throw invalid();
    // A draft can look numeric (or Boolean) even when its operands are
    // incomplete or incompatible. Apply the same pin checks as loop wrapping.
    if (realFunctions.has(k) || comparisonOps.has(k) || booleanOps.has(k) ||
        ["constant", "negate", "absolute", "reciprocal", "add", "subtract",
          "multiply", "divide", "in_range", "clamp", "select", "array", "index",
          "append", "size", "sum", "concat", "length", "byte_length", "case"].includes(k))
      checkWrapOperation(n, id => types.get(byId.get(id)));
    try {
      typeOf(current(), n.id, types);
    } catch {
      throw invalid();
    }
  }
  const ty = types.get(source);
  if (!["number", "bool", "text", "array"].includes(ty))
    throw Error(t("固定入力には数値・真偽値・文字列・数値配列を接続してください。",
      "A fixed input requires a number, Boolean, text or number array."));
  return ty;
}

// Operand types in pin order, limited to the types supported by fixedLoopSource.
// For index and append, input 0 takes an array and input 1 takes a number.
function loopTargetTypes(child) {
  switch (child?.op) {
    case "add": case "subtract": case "multiply": case "divide": case "greater":
      return ["number", "number"];
    case "negate": case "absolute": case "reciprocal":
      return ["number"];
    case "bool_and": case "bool_or": case "bool_xor":
      return ["bool", "bool"];
    case "bool_not":
      return ["bool"];
    case "concat":
      return ["text", "text"];
    case "length": case "byte_length":
      return ["text"];
    case "size": case "sum":
      return ["array"];
    case "index": case "append":
      return ["array", "number"];
    default:
      return null;
  }
}

function loopTargetInputs(body, {child, index}, ty, id) {
  const expected = loopTargetTypes(child);
  if (!body.graph.nodes.includes(child) || !expected ||
      !Number.isInteger(index) || index < 0 || index >= expected.length)
    throw Error(t("ループ内の接続先を選び直してください。", "Select the loop input target again."));
  const previous = child.inputs ?? [];
  if (!Array.isArray(previous) || previous.length > expected.length ||
      (index < previous.length && previous[index] !== ""))
    throw Error(t("未接続の端子を選択してください。", "Choose an unwired pin."));
  if (expected[index] !== ty || previous.some((source, i) =>
      source && (source === child.id || typeOf(body, source) !== expected[i])))
    throw Error(t("ループ内の端子に合う型を接続してください。",
      "Connect a value matching the input type in the loop."));
  // Preserve operand order even when wiring the right input first.
  const inputs = previous.slice();
  while (inputs.length <= index) inputs.push("");
  inputs[index] = id;
  while (inputs.at(-1) === "") inputs.pop();
  return inputs;
}

function addFixedLoopInput(loop, sourceId, target = null) {
  if (composing || drag)
    throw Error(t("文字入力とドラッグを終了してください。", "Finish text composition and dragging first."));
  const body = fixedLoopBody(loop);
  const list = body.graph.nodes, args = params(body), parent = nodes();
  const byId = new Map(parent.map(n => [n.id, n]));
  const inputs = loop.inputs || [];
  const offset = op(loop) === "while_loop" ? 1 : 0;
  if (byId.size !== parent.length || new Set(list.map(n => n.id)).size !== list.length ||
      args.length < 2 || args[1].op.param.ty !== "number" ||
      args.some((p,i) => p.op.param.index !== i || p.inputs?.length) ||
      inputs.length + offset !== args.length ||
      Array.from(inputs).some(id => !id || !byId.has(id) || id === loop.id))
    throw Error(t("既存のループ入力をすべて配線し、本体の引数番号を0から連番にしてください。",
      "Wire all existing loop inputs and number body parameters consecutively from zero."));
  const links = graph => graph.reduce((sum, n) =>
    sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  if (list.length >= 1024 || parent.length > 1024 || links(parent) >= 4096 || links(list) > 4096)
    throw Error(t("ノード数または配線数の上限を超えます。", "The node or wiring limit would be exceeded."));
  const ty = fixedLoopSource(loop, sourceId, byId);

  // Reusing an unresolved ID would silently connect a draft wire, assign a
  // missing stop/output, or repurpose an orphaned layout entry.
  const key = libraryKey(body);
  const saved = project.layout.onm3?.[key] || {};
  const reserved = new Set([body.output, body.stop, ...(body.exports || []), ...Object.keys(saved)]);
  for (const n of list) {
    reserved.add(n.id);
    for (const ref of [...(n.inputs || []), ...(n.after || [])]) reserved.add(ref);
  }
  for (const edge of Object.keys(project.layout.wireRoutes?.[key] || {})) {
    try {
      const endpoints = JSON.parse(edge);
      if (Array.isArray(endpoints)) {
        reserved.add(endpoints[0]);
        reserved.add(endpoints[1]);
      }
    } catch { /* Ignore opaque layout keys that are not route tuples. */ }
  }
  let id = sourceId;
  for (let i = 1; reserved.has(id); i++) id = "arg" + i;
  const param = {id, op: {param: {index: args.length, ty}}};
  if (id !== sourceId) param.label = sourceId;

  // Unsaved nodes occupy nonnegative automatic columns. Use a free slot
  // in the column to their left, without changing the current graph scope.
  const x = -234;
  let y = 0;
  for (const n of list) {
    const p = saved[n.id];
    if (Number.isFinite(p?.x) && Number.isFinite(p?.y) && Math.abs(p.x - x) < 190)
      y = Math.max(y, p.y + height(n) + 40);
  }
  const linked = target === null ? null : loopTargetInputs(body, target, ty, id);
  if (linked && links(list) + linked.length - (target.child.inputs?.length || 0) > 4096)
    throw Error(t("配線数の上限を超えます。", "The wiring limit would be exceeded."));
  const nextList = list.map(n => n === target?.child ? {...n, inputs:linked} : n);
  nextList.push(param);
  const diagram = measureLoopDiagram(nextList);
  const raw = positions(), pivot = raw.get(loop.id);
  const parentLayout = project.layout.onm3?.[layoutKey()] || {};
  const updatedLoop = {...loop, inputs:[...inputs, sourceId]};
  const growth = height(updatedLoop) - height(loop);
  const layout = new Map(Object.entries(parentLayout));
  for (const [nodeId, p] of raw) {
    const point = {...parentLayout[nodeId], ...p};
    if (p.y > pivot.y && Math.abs(p.x - pivot.x) < 174) point.y += growth;
    layout.set(nodeId, point);
  }
  const bodyLayout = {...saved, [id]: {x, y}};
  if (linked) {
    // Preflight both graphs and their layout before recording a single undo.
    const owner = current();
    function update(d) {
      if (d === body) return {...d, graph:{...d.graph, nodes:nextList}};
      if (d !== owner) return d;
      return {...d, graph:{...d.graph, nodes:parent.map(n => n === loop ? updatedLoop : n)}};
    }
    const onm3 = {...project.layout.onm3, [layoutKey()]:Object.fromEntries(layout), [key]:bodyLayout};
    const candidate = {...update(project), subgraphs:defs().map(update), layout:{...project.layout, onm3}};
    if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
      throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  }
  change(() => {
    list.push(param);
    inputs.push(sourceId);
    if (linked) target.child.inputs = linked;
    storePositions(layout);
    project.layout.onm3[key] = bodyLayout;
    selected = new Set([loop.id]);
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  fit();
  return id;
}
// Inline editing changes a definition, so the entire call path must be
// private. Check again on commit: drafts can change while a dialog is open.
function ownsLoopBody(loop, body) {
  if (!body || !loop?.op) return false;
  const kind = op(loop);
  if ((kind !== "for_loop" && kind !== "while_loop") ||
      !same(body, loop.op[kind]?.body)) return false;

  return exclusivelyOwnsRegion(loop, body);
}

function exclusivelyOwnsRegion(caller, body) {
  const definitions = defs();
  if (!body || body === project || !caller?.op || !Number.isInteger(scope) || scope < 0 ||
      scope > definitions.length) return false;
  // Index exact versions once. A second edge counts even if it comes from
  // the same node (two branch arms, repeated sequence steps, or cleanup).
  const index = new Map();
  for (const d of definitions) {
    const key = libraryKey(d);
    index.set(key, index.has(key) ? null : {definition:d, uses:0});
  }
  if (index.get(libraryKey(body))?.definition !== body) return false;
  for (const parent of [project, ...definitions]) {
    for (const caller of parent.graph.nodes) {
      for (const target of graphTargets(caller.op)) {
        const entry = index.get(libraryKey(target));
        if (entry && ++entry.uses === 1) {
          entry.parent = parent;
          entry.caller = caller;
        }
      }
    }
  }

  // Follow incoming edges iteratively, including definitions outside the
  // visible frame trail. Unrelated, incomplete drafts need not be valid.
  const visited = new Set();
  let owner = body;
  while (true) {
    if (visited.has(owner)) return false;
    visited.add(owner);
    const ids = new Set();
    for (const n of owner.graph.nodes) {
      if (!n.id?.trim() || ids.has(n.id)) return false;
      ids.add(n.id);
    }
    if (owner === project) return true;
    const entry = index.get(libraryKey(owner));
    if (!entry || entry.definition !== owner || entry.uses !== 1 || !owner.id.trim())
      return false;
    if (owner === body && (entry.parent !== current() || entry.caller !== caller))
      return false;
    owner = entry.parent;
  }
}

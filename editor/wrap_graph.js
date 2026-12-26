// Only move operations whose behavior can safely repeat. Type inference alone
// is insufficient here: a draft comparison can report bool despite missing pins.
function checkWrapOperation(n, type) {
  const k = op(n), inputs = n.inputs || [];
  const types = inputs.map(type);
  const matches = (...expected) => types.length === expected.length &&
    types.every((ty, i) => ty === expected[i]);
  let ok;
  if (k === "constant") ok = matches();
  else if (realFunctions.has(k))
    ok = k === "power" ? matches("number", "number") :
      matches("number") || (k === "log" && matches("number", "number"));
  else if (["negate", "absolute", "reciprocal"].includes(k)) ok = matches("number");
  else if (["add", "subtract", "multiply", "divide"].includes(k) || comparisonOps.has(k))
    ok = matches("number", "number") || (["equal", "not_equal"].includes(k) &&
      (matches("bool", "bool") || matches("text", "text")));
  else if (booleanOps.has(k)) ok = k === "bool_not" ? matches("bool") : matches("bool", "bool");
  else if (k === "in_range" || k === "clamp") ok = matches("number", "number", "number");
  else if (k === "select") ok = types.length === 3 && types[0] === "bool" && types[1] === types[2];
  else if (k === "array_trip_count") ok = types.length >= 2 && types.every(ty => ty === "array");
  else if (k === "array") ok = types.every(ty => ty === "number");
  else if (k === "index" || k === "append") ok = matches("array", "number");
  else if (k === "size" || k === "sum") ok = matches("array");
  else if (k === "concat") ok = matches("text", "text");
  else if (k === "length" || k === "byte_length") ok = matches("text");
  else if (k === "case") {
    checkCaseTypes(n.op.case.arms, n.op.case.default);
    ok = matches("text");
  } else {
    throw Error(t("この処理は枠にまとめられません。", "Cannot wrap this operation in a region.") + " " + n.id);
  }
  if (!ok) throw Error(t("入力数と型を確認してください。", "Check input count and types.") + " " + n.id);
}

function loopWrapPlan(region = selected) {
  return regionWrapPlan(region, "loop");
}

function regionWrapPlan(region, kind) {
  const graph = current(), list = nodes();
  libraryIndex(defs());
  const fresh = leafIdFactory();
  const stepId = fresh(kind === "branch" ? "matched" : "step");
  const inside = list.filter(n => region.has(n.id));
  const outside = list.filter(n => !region.has(n.id));
  if (!inside.length || inside.length !== region.size)
    throw Error(t("まとめる処理を選択してください。", "Select the operations to wrap."));
  const byId = new Map(list.map(n => [n.id, n]));
  const inputs = [...new Set(inside.flatMap(n => n.inputs || []).filter(id => !region.has(id)))];
  if (byId.size !== list.length || inputs.some(id => !id || !byId.has(id)))
    throw Error(t("未接続の入力または重複した ID を確認してください。", "Check unwired inputs or duplicate IDs."));
  if (defs().length + (kind === "branch" ? 2 : 1) > 256 ||
      inside.length + inputs.length + (kind === "loop" ? 1 : 0) > 1024)
    throw Error(t("サブグラフまたはノード数の上限を超えます。", "Too many subgraphs or nodes."));

  const users = new Map(list.map(n => [n.id, []]));
  const pending = new Map();
  const special = new Set(["port", "history", "iterations", "collect", "timing_tap", "stream_tap", "enum_case"]);
  for (const n of list) {
    const crosses = id => region.has(id) !== region.has(n.id);
    const restricted = id => {
      const source = byId.get(id);
      return crosses(id) && (special.has(op(n)) || (source && ["port", "history", "iterations", "collect"].includes(op(source))));
    };
    if (n.after?.some(crosses) || n.inputs?.some(restricted))
      throw Error(t("順序線・追加出力・履歴・条件付き収集・専用端子を分割できません。",
        "Keep order, port, history, iteration count, collection and dedicated connections together."));
    const dependencies = [...(n.inputs || []), ...(n.after || [])];
    pending.set(n.id, dependencies.length);
    for (const id of dependencies) users.get(id)?.push(n.id);
  }
  // Comparisons and order links can form cycles that type inference does
  // not follow. Check the dependencies of the selection and count candidates
  // without rejecting an unrelated, disconnected draft.
  const ready = new Set(list.filter(n => pending.get(n.id) === 0).map(n => n.id));
  for (const id of ready) {
    for (const next of users.get(id)) {
      pending.set(next, pending.get(next) - 1);
      if (!pending.get(next)) ready.add(next);
    }
  }
  if (inside.some(n => !ready.has(n.id)))
    throw Error(t("循環または未接続の入力を確認してください。",
      "Check the selection for cycles or missing inputs."));
  // Count and state cannot come from anything scheduled after this loop.
  const downstream = new Set(region);
  for (const id of downstream)
    for (const next of users.get(id)) downstream.add(next);
  if (inputs.some(id => downstream.has(id)))
    throw Error(t("循環を避けるため、途中のノードも選択してください。",
      "Include intermediate nodes to avoid a dependency cycle."));

  const used = new Set([...outside.flatMap(n => n.inputs || []),
    graph.output, graph.stop, ...(graph.exports || [])]);
  const outputs = inside.filter(n => used.has(n.id));
  if (outputs.length !== 1)
    throw Error(t("選択範囲の外へ渡す出力を1つにしてください。",
      "Select a region with exactly one output used outside it."));
  const output = outputs[0].id;
  const seen = new Map();
  const type = id => typeOf(graph, id, seen);
  for (const id of [...inputs, ...region]) {
    if (!["number", "bool", "text", "array"].includes(type(id)))
      throw Error(t("数値・真偽値・文字列・数値配列のみ対応しています。",
        "Use numbers, booleans, text or number arrays.") + " " + id);
  }
  for (const n of inside) checkWrapOperation(n, type);
  if (kind === "branch") {
    const fallbacks = inputs.filter(id => type(id) === type(output));
    if (!fallbacks.length)
      throw Error(t("既定の値に使うため、出力と同じ型の入力を枠の外に残してください。",
        "Leave an input of the output type outside the rectangle for the fallback."));
    const selectors = new Map();
    for (const n of outside) {
      if (!n.id || !ready.has(n.id) || downstream.has(n.id) || op(n) === "display") continue;
      try {
        const ty = type(n.id);
        if (ty !== "text" && ty !== "bool") continue;
        if ((comparisonOps.has(op(n)) || booleanOps.has(op(n)) || op(n) === "concat") &&
            n.inputs?.length !== count(n)) continue;
        selectors.set(n.id, ty);
      } catch { /* An unrelated unfinished node cannot be a selector. */ }
    }
    if (!selectors.size)
      throw Error(t("条件に使う真偽値か文字列を枠の外に用意してください。囲んだ処理の結果には接続できません。",
        "Place a Boolean or text selector outside the rectangle, independent of its result."));
    return {inputs, output, stepId, fallbackId:fresh("fallback"), selectors, fallbacks};
  }
  if (kind === "sequence") {
    if (inputs.length !== 1)
      throw Error(t("順次領域に渡す入力元を1つにしてください。定数も一緒に囲めます。",
        "Use one input source for a sequence. You can include constants in the rectangle."));
    return {inputs, output, stepId};
  }
  const states = inputs.filter(id => type(id) === "number");
  if (type(output) !== "number" || !states.length)
    throw Error(t("初期値と最終値には数値が必要です。",
      "A numeric initial input and numeric output are required."));
  const stops = inside.filter(n => type(n.id) === "bool").map(n => n.id);
  const counts = outside.filter(n => {
    if (!ready.has(n.id) || downstream.has(n.id) || ["port", "history", "iterations", "collect", "display"].includes(op(n))) return false;
    if (op(n) === "constant") {
      const raw = n.op.constant;
      let v = raw;
      if (raw?.dtype === "f64" && typeof raw.value === "string") {
        try { v = Number(numericLiteral("f64", raw.value).value); }
        catch { return false; }
      }
      return Number.isInteger(v) && v >= 0 && v <= 100000;
    }
    // An unrelated unfinished draft cannot supply a count.
    try { return type(n.id) === "number"; } catch { return false; }
  }).map(n => n.id);
  return { inputs, output, states, stops, counts, stepId };
}

// Keep the count to the left of the collapsed frame. Move it up as
// needed without displacing controls or overwriting a manual position.
function wrapCountPosition(anchor, layout, countNode) {
  const x = anchor.x - 234, h = height(countNode);
  let y = anchor.y;
  const occupied = [];
  function avoid(p, width, height) {
    if (p.x + width + 24 > x && p.x < x + 174 + 24)
      occupied.push({top:p.y, bottom:p.y + height});
  }
  for (const n of nodes()) {
    const p = layout.get(n.id);
    if (p) avoid(p, 174, height(n));
  }
  for (const note of annotationItems()) avoid(note, 216, 136);
  for (const box of occupied.sort((a,b) => b.bottom - a.bottom)) {
    if (box.bottom + 24 <= y) break;
    if (box.top < y + h + 24) y = box.top - h - 32;
  }
  return {x, y};
}

function wrapLoopSelection(kind, {state, count, iterations, stop, limit, history = false} = {}, region = selected) {
  if (composing) return false;
  const plan = loopWrapPlan(region), isFor = kind === "for_loop";
  if ((!isFor && kind !== "while_loop") || !plan.states.includes(state))
    throw Error(t("ループの種類と初期値を確認してください。", "Check the loop kind and initial input."));
  let countNode;
  if (isFor && iterations !== undefined) {
    if (!Number.isInteger(iterations) || iterations < 0 || iterations > 100000)
      throw Error(t("反復回数は 0～100000 の整数で指定してください。",
        "Enter an integer count from 0 to 100,000."));
    // The selection is replaced by one loop and one count constant.
    if (nodes().length - region.size + 2 > 1024)
      throw Error(t("回数ノードを追加すると1024ノードを超えます。",
        "Adding a count would exceed the 1024-node limit."));
    count = loopNodeIdFactory()("count");
    countNode = {id:count, label:"反復回数 / Iteration count", op:{constant:iterations}};
  } else if (isFor && !plan.counts.includes(count))
    throw Error(t("有効な回数入力を選択してください。", "Choose a valid count input."));
  if (!isFor && (!plan.stops.includes(stop) || !Number.isInteger(limit) || limit < 1 || limit > 100000))
    throw Error(t("真偽値の停止条件と1～100000の整数の上限が必要です。",
      "Select a Boolean stop and an integer limit from 1 to 100000."));

  if (history && (!isFor || scope || history !== true))
    throw Error(t("反復履歴の表示はメインの For で利用できます。", "History display requires a For in Main."));
  if (history && nodes().length - region.size + 3 + (countNode ? 1 : 0) > 1024)
    throw Error(t("反復履歴を追加すると1024ノードを超えます。", "Adding history would exceed the 1024-node limit."));

  const inside = nodes().filter(n => region.has(n.id));
  const extra = plan.inputs.filter(id => id !== state);
  const body = clone(inside);
  // Reuse source IDs locally so repeated uses, input order and routed wires
  // require no rewriting. Only the iteration index needs a fresh local ID.
  const args = [state, ...extra].map((id, i) => ({
    id, op: {param: {index: i ? i + 1 : 0, ty: typeOf(current(), id)}}
  }));
  body.push(...args);
  const index = uid("iteration", body);
  body.push({id:index, op:{param:{index:1, ty:"number"}}});
  const def = {id:plan.stepId, version:1, output:plan.output,
    graph:{nodes:body}, ...(!isFor && {stop})};
  const loop = {id:plan.output, op:{[kind]:{body:ref(def), ...(!isFor && {max_iterations:limit})}},
    inputs:[...(isFor ? [count] : []), state, ...extra]};
  return commitRegionWrap(region, plan, def, args, loop, {index, countNode, history});
}

function wrapSequenceSelection(region) {
  if (composing || job || dbg.worker || drag || wire) return false;
  const plan = regionWrapPlan(region, "sequence");
  const input = plan.inputs[0];
  const arg = {id:input, op:{param:{index:0, ty:typeOf(current(), input)}}};
  const body = clone(nodes().filter(n => region.has(n.id)));
  body.push(arg);
  const def = {id:plan.stepId, version:1, output:plan.output, graph:{nodes:body}};
  const frame = {id:plan.output, op:{sequence:{steps:[ref(def)]}}, inputs:[input]};
  return commitRegionWrap(region, plan, def, [arg], frame);
}

function prepareRegionWrap(region, plan, def, args, frame, {index, countNode, history}) {
  const inside = nodes().filter(n => region.has(n.id));
  const body = def.graph.nodes;
  // The editor-draft reader budgets each graph independently.
  const links = list => list.reduce((sum, n) =>
    sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  if (links(body) > 4096 ||
      links(nodes().filter(n => !region.has(n.id))) + frame.inputs.length + (history ? 2 : 0) > 4096)
    throw Error(t("配線数が 4096 本を超えるため囲めません。",
      "Wrapping would exceed the 4096-link limit."));
  const original = node(plan.output);
  if (original.label !== undefined) frame.label = original.label;
  const raw = positions(), key = str(ref(def));
  const saved = project.layout.onm3?.[layoutKey()] || {};
  const layout = new Map([...inside, ...args].map(({id}) =>
    [id, {...saved[id], ...raw.get(id)}]));
  if (index) {
    const left = Math.min(...[...layout.values()].map(p => p.x));
    const bottom = Math.max(...[...layout].map(([id,p]) => p.y + height(node(id))));
    layout.set(index, {x:left, y:bottom + 40});
  }
  // Branches can be sized from their full input list. Loops must first
  // register their body so count(frame) can see the iteration parameters.
  return (target, owner) => {
    const mapping = new Map([...inside, ...args].map(({id}) => [id,id]));
    copyWireRoutes(inside, key, mapping, 0, target.layout);
    const parentLayout = new Map(Object.entries(saved));
    const anchor = raw.get(original.id);
    const growth = Math.max(0, height(frame) - height(original));
    for (const n of nodes()) {
      if (region.has(n.id) && n.id !== plan.output) parentLayout.delete(n.id);
      else {
        const point = {...saved[n.id], ...raw.get(n.id)};
        if (point.y > anchor.y && Math.abs(point.x - anchor.x) < 174) point.y += growth;
        parentLayout.set(n.id, point);
      }
    }
    if (countNode) parentLayout.set(countNode.id, wrapCountPosition(anchor, parentLayout, countNode));
    target.layout.onm3 = {...target.layout.onm3, [layoutKey()]:Object.fromEntries(parentLayout),
      [key]:Object.fromEntries(layout)};
    owner.graph.nodes = owner.graph.nodes.flatMap(n =>
      n.id === original.id ? [frame] : region.has(n.id) ? [] : [n]);
    if (countNode) owner.graph.nodes.push(countNode);
  };
}

function commitRegionWrap(region, plan, def, args, frame, options = {}) {
  const {history} = options;
  const install = prepareRegionWrap(region, plan, def, args, frame, options);
  change(() => {
    defs().push(def);
    install(project, current());
    // Plan on the wrapped graph so ID reservations and routes include the
    // new count and frame. Commit all nodes in this single undo entry.
    if (history) {
      const {added, onm3} = planLoopHistory(frame);
      if (added) {
        nodes().push(...added);
        project.layout.onm3 = onm3;
      }
    }
    if (new TextEncoder().encode(str(project)).length >= 8 * 1024 * 1024)
      throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
    selected = new Set([frame.id]);
    expandedLoop = frame;
    inlineSize = frame.op.sequence ? sequenceSize() : expandedLoopSize(def);
  });
  if (node(frame.id) !== frame) return false;
  fit();
  return true;
}

// Build and validate an isolated candidate. Reading the draft with the Rust
// validator checks the selector, both signatures and all callers without running it.
async function wrapBranchSelection(region, {selector, fallback, key}, before, stillCurrent) {
  const plan = regionWrapPlan(region, "branch");
  const ty = plan.selectors.get(selector);
  if (!ty || !plan.fallbacks.includes(fallback))
    throw Error(t("条件と既定の入力を選択してください。", "Choose a selector and a fallback input."));
  if (ty === "text" && /[\uD800-\uDFFF]/u.test(key))
    throw Error(t("無効な Unicode 文字を修正してください。", "Correct the invalid Unicode text."));
  const args = plan.inputs.map((id, index) => ({
    id, op:{param:{index, ty:typeOf(current(), id)}},
  }));
  const body = clone(nodes().filter(n => region.has(n.id)));
  const matched = {id:plan.stepId, version:1, output:plan.output, graph:{nodes:[...body, ...args]}};
  const other = {id:plan.fallbackId, version:1, output:fallback, graph:{nodes:clone(args)}};
  const operation = ty === "text"
    ? {text_branch:{arms:{[key]:ref(matched)}, default:ref(other)}}
    : {branch:{when_true:ref(matched), when_false:ref(other)}};
  // A selector can also be a data input. Keep the two distinct connections.
  const frame = {id:plan.output, op:operation, inputs:[selector, ...plan.inputs]};
  const draft = clone(project);
  const owner = scope ? draft.subgraphs[scope - 1] : draft;
  // prepareRegionWrap replaces the list without mutating its members.
  // Retain unaffected control identities for session-only panel settings.
  owner.graph.nodes = nodes();
  draft.subgraphs.push(matched, other);
  prepareRegionWrap(region, plan, matched, args, frame, {})(draft, owner);
  await validateBranchCandidate(draft, scope, frame, before, matched);
  if (!stillCurrent())
    throw Error(t("編集対象が変わりました。選択し直してください。",
      "The diagram changed. Select the nodes again."));
  change(() => {
    current().graph.nodes = owner.graph.nodes;
    defs().push(matched, other);
    project.layout = draft.layout;
    selected = new Set([frame.id]);
    expandedLoop = frame;
    inlineSize = {w:620, h:340};
  });
  if (node(frame.id) !== frame) throw Error($("report").textContent);
  fit();
}

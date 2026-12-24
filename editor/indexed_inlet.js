// Keep N as a live upper bound. The body receives the array unchanged and
// exposes array[i] as an ordinary numeric output for the user to wire.
function addIndexedLoopInput(loop, sourceId, shortest = null) {
  if (scope !== 0 || !loop?.op?.for_loop || !sourceId || wire !== sourceId ||
      composing || drag || job || dbg.worker || document.querySelector("dialog[open]"))
    throw Error(t("メインの展開した For に配列を接続してください。",
      "Wire an array to an expanded For in Main."));
  const body = fixedLoopBody(loop);
  const parent = nodes(), list = body.graph.nodes;
  const byId = new Map(parent.map(n => [n.id, n]));
  const args = params(body), inputs = loop.inputs;
  if (args.length < 2 || args[1].op.param.ty !== "number" ||
      args.some((n, i) => n.op.param.index !== i || n.inputs?.length) ||
      !Array.isArray(inputs) || inputs.length !== args.length ||
      Array.from(inputs).some(id => !id || id === loop.id || !byId.has(id)))
    throw Error(t("既存の入力を配線し、引数番号を0から連番にしてください。",
      "Wire existing inputs and number the parameters consecutively from zero."));
  const paired = args.slice(2).some(p => p.op.param.ty === "array");
  const first = inputs.at(-1);
  let limit, zero;
  const invalid = () => Error(t("既存の要素入力と回数の配線を確認してください。",
    "Check the existing indexed input and count wiring."));
  if (paired) {
    const arrayParam = args.at(-1);
    if (args.length < 3 || arrayParam.op.param.ty !== "array" ||
        args.slice(2, -1).some(p => p.op.param.ty === "array") ||
        inputs.slice(0, -1).includes(first) || first === sourceId ||
        arrayParam.after?.length || args[1].after?.length ||
        !list.some(p => p.op === "index" && p.inputs?.length === 2 &&
          p.inputs[0] === arrayParam.id && p.inputs[1] === args[1].id && !p.after?.length))
      throw invalid();
    const old = byId.get(inputs[0]);
    if (old.op !== "clamp" || old.inputs?.length !== 3 || old.after?.length) throw invalid();
    const size = byId.get(old.inputs[0]);
    zero = byId.get(old.inputs[1]);
    limit = byId.get(old.inputs[2]);
    if (size?.op !== "size" || size.inputs?.length !== 1 || size.inputs[0] !== first ||
        size.after?.length || !zero || !limit || zero === limit ||
        zero.after?.length || [zero, limit].some(p => op(p) !== "constant" || p.inputs?.length) ||
        zero.op.constant !== 0 || !Number.isInteger(limit.op.constant) ||
        limit.op.constant < 0 || limit.op.constant > 100000)
      throw invalid();
    // Existing arguments already use these pins. Validate their dependencies
    // with an empty pin list but keep the loop as the forbidden predecessor.
    const boundary = {inputs:[]}, sources = new Map(byId);
    sources.set(loop.id, boundary);
    if (fixedLoopSource(boundary, first, sources) !== "array" ||
        fixedLoopSource(boundary, limit.id, sources) !== "number") throw invalid();
  } else {
    if (shortest !== null) throw invalid();
    limit = byId.get(inputs[0]);
    const n = limit.op.constant;
    if (op(limit) !== "constant" || limit.inputs?.length || !Number.isInteger(n) || n < 0 || n > 100000)
      throw Error(t("回数には0～100000の整数定数を接続してください。",
        "Connect an integer constant from 0 to 100000 to the count pin."));
  }
  const links = group => group.reduce((sum, item) =>
    sum + (item.inputs?.length || 0) + (item.after?.length || 0), 0);
  if (parent.length + (paired ? 2 : 3) > 1024 || list.length + 2 > 1024 ||
      links(parent) + (paired ? 6 : 5) > 4096 || links(list) + 2 > 4096)
    throw Error(t("ノード数または配線数の上限を超えます。",
      "The node or wiring limit would be exceeded."));
  if (fixedLoopSource(loop, sourceId, byId) !== "array")
    throw Error(t("数値配列の出力を選択してください。", "Choose a number array output."));
  const types = new Map();
  for (let i = 1; i < inputs.length; i++) {
    const expected = args[i === 1 ? 0 : i].op.param.ty;
    if (str(typeOf(project, inputs[i], types)) !== str(expected))
      throw Error(t("既存の入力の型を確認してください。", "Check the existing input types."));
  }

  const main = layoutKey(), key = libraryKey(body);
  const layout = project.layout, saved = layout.onm3, routes = layout.wireRoutes;
  const compact = layout.loopPositions;
  for (const data of [saved, saved?.[main], saved?.[key], routes, routes?.[main],
      routes?.[key], compact, compact?.[key]])
    if (data !== undefined && (!data || typeof data !== "object" || Array.isArray(data)))
      throw Error(t("配置情報を確認してください。", "Check the layout data."));
  if (Object.hasOwn(routes?.[main] || {}, str([sourceId, loop.id, inputs.length])))
    throw Error(t("追加する入力の配線経路が既にあります。",
      "A saved route already exists for the new input."));

  if (paired && shortest === null) return chooseArrayLength(loop, sourceId, first);
  if (paired && typeof shortest !== "boolean") throw invalid();
  const ids = arrayLoopIds(true);
  const added = paired ? [
    {id:ids.size, label:"配列の反復回数 / Array trip count", op:{array_trip_count:{shortest}},
      inputs:[first, sourceId]},
    {id:ids.clamp, label:"反復回数 / Iterations", op:"clamp", inputs:[ids.size, zero.id, limit.id]},
  ] : [
    {id:ids.size, label:"要素数 / Count", op:"size", inputs:[sourceId]},
    {id:ids.lower, label:"回数の下限 / Minimum count", op:{constant:0}},
    {id:ids.clamp, label:"反復回数 / Iterations", op:"clamp", inputs:[ids.size, ids.lower, limit.id]},
  ];
  const nextInputs = [ids.clamp, ...inputs.slice(1), sourceId];
  const updatedLoop = {...loop, inputs:nextInputs};
  const reserved = {...saved?.[key], ...compact?.[key]};
  const array = innerNodeId(loop, body, "array", reserved);
  const element = innerNodeId(loop, body, "element", reserved);
  const param = {id:array, label:paired ? "配列 B / Array B" : "配列 / Array", op:{param:{index:args.length, ty:"array"}}};
  const index = {id:element, label:paired ? "今回の要素 B / Current element B" : "今回の要素 / Current element", op:"index", inputs:[array, args[1].id]};
  const nextList = [...list, param, index];
  const bodyLayout = {...saved?.[key], [array]:innerNodePosition(body, saved?.[key] || {}, param)};
  bodyLayout[element] = innerNodePosition({...body, graph:{nodes:[...list, param]}}, bodyLayout, index);

  // Freeze automatic positions before introducing new dependencies. Reserve
  // space below the loop and keep the new cards clear of nodes and notes.
  const raw = positions(), pivot = raw.get(loop.id);
  const growth = height(updatedLoop) - height(loop);
  const map = new Map(Object.entries(saved?.[main] || {}));
  const x = pivot.x - 468;
  let y = pivot.y;
  function avoid(p, width, h) {
    if (p.x + width + 24 > x && p.x < x + 234 + 174 + 24)
      y = Math.max(y, p.y + h + 40);
  }
  for (const item of parent) {
    const p = {...map.get(item.id), ...raw.get(item.id)};
    if (p.y > pivot.y && Math.abs(p.x - pivot.x) < 174) p.y += growth;
    map.set(item.id, p);
    avoid(p, 174, height(item));
  }
  for (const note of annotationItems()) avoid(note, 216, 136);
  map.set(ids.size, {x, y});
  if (!paired) map.set(ids.lower, {x, y:y + 132});
  map.set(ids.clamp, {x:x + 234, y:paired ? y : y + 66});
  const onm3 = {...saved, [main]:Object.fromEntries(map), [key]:bodyLayout};
  const updated = {...body, graph:{...body.graph, nodes:nextList}};
  const candidate = {...project, layout:{...layout, onm3},
    graph:{...project.graph, nodes:[...parent.map(p => p === loop ? updatedLoop : p), ...added]},
    subgraphs:defs().map(d => d === body ? updated : d)};
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  const diagram = measureLoopDiagram(nextList);
  change(() => {
    parent.push(...added);
    loop.inputs = nextInputs;
    list.push(param, index);
    layout.onm3 = onm3;
    selected = new Set([loop.id]);
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  fit();
  revealIndexedElement(element);
  return element;
}

function revealIndexedElement(element) {
  const added = Array.from($("nodes").querySelectorAll(".inlineLoop .loopBodyNode"))
    .find(b => b.dataset.bodyId === element);
  added?.focus({preventScroll:true});
  added?.scrollIntoView({block:"nearest", inline:"nearest"});
}

function chooseArrayLength(loop, source, first) {
  const previous = str(project);
  const dialog = el(document.body, "dialog");
  dialog.id = "secondInletDialog";
  dialog.setAttribute("aria-labelledby", "secondTitle");
  el(dialog, "h2", t("2つの配列を反復", "Iterate over two arrays")).id = "secondTitle";
  el(dialog, "p", first + " · " + source);
  el(dialog, "p", t("既定では長さが異なると実行時に停止します。元の回数は引き続き上限です。",
    "Unequal lengths cause a runtime error by default. The original count remains the upper bound."));
  const label = el(dialog, "label");
  const shortest = el(label, "input");
  shortest.type = "checkbox";
  shortest.id = "secondShortest";
  label.append(t("短い配列の末尾で終了する", "Stop at the end of the shorter array"));
  const actions = el(dialog, "div");
  button(actions, t("取消", "Cancel"), () => { if (!composing) dialog.close(); });
  button(actions, t("追加", "Add"), () => {
    if (composing || !dialog.open) return;
    dialog.close();
    try {
      if (wire !== source || node(loop.id) !== loop || str(project) !== previous)
        throw Error(t("配線をやり直してください。", "Choose the wire again."));
      addIndexedLoopInput(loop, source, shortest.checked);
    } catch (error) { fail(error.message); }
  }, "primary").id = "secondApply";
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => dialog.remove();
  dialog.showModal();
}

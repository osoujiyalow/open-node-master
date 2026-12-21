// Templated For loop built from ordinary graph nodes. Reserve dangling
// references too: adding a template must not repair unrelated draft wires.
function arrayLoopIds(bounded) {
  const owner = current();
  const reserved = new Set([owner.output, owner.stop, ...(owner.exports || []),
    ...Object.keys(project.layout.onm3?.[layoutKey()] || {})]);
  for (const n of nodes()) {
    reserved.add(n.id);
    for (const id of [...(n.inputs || []), ...(n.after || [])]) reserved.add(id);
  }
  for (const key of Object.keys(project.layout.wireRoutes?.[layoutKey()] || {})) {
    try {
      const edge = JSON.parse(key);
      if (Array.isArray(edge)) {
        reserved.add(edge[0]);
        reserved.add(edge[1]);
      }
    } catch { /* Not a wire tuple. */ }
  }
  function fresh(prefix) {
    let i = 1;
    while (reserved.has(prefix + i)) i++;
    return prefix + i;
  }
  const names = new Set(defs().map(d => d.id));
  const callers = new Map();
  for (const graph of [project, ...defs()]) {
    for (const {op: operation} of graph.graph.nodes) {
      const sequence = operation.sequence;
      for (const target of [operation.call, operation.for_loop?.body, operation.while_loop?.body,
        ...(sequence?.steps || []), sequence?.cleanup]) {
        if (!target) continue;
        names.add(target.id);
        if (graph === project || owner === project) continue;
        const key = libraryKey(target);
        if (!callers.has(key)) callers.set(key, new Set());
        callers.get(key).add(libraryKey(graph));
      }
    }
  }
  // The root is outside the depth limit. Follow every caller chain of
  // the owner, even unused definitions and shared paths of different depths.
  if (owner !== project) {
    let level = new Set([libraryKey(owner)]);
    for (let depth = 2; level.size; depth++) {
      if (depth > 32)
        throw Error(t("サブグラフの入れ子は32段までです。",
          "Subgraphs may be nested at most 32 levels deep."));
      const parents = new Set();
      for (const key of level)
        for (const caller of callers.get(key) || []) parents.add(caller);
      level = parents;
    }
  }
  let i = 1;
  while (true) {
    const id = "arraySum" + i++, key = libraryKey({id, version:1});
    if (names.has(id) || ["onm3", "wireRoutes", "annotations"].some(field =>
      Object.hasOwn(project.layout[field] || {}, key))) continue;
    return {
      size:fresh("size"), zero:fresh("zero"), loop:fresh("for_loop"), body:id,
      ...(bounded && {lower:fresh("countZero"), limit:fresh("limit"), clamp:fresh("clamp")}),
    };
  }
}

function arrayLoopLayout(sourceId, ids, body) {
  // Use the collapsed coordinates. Expanding the new loop will open a
  // temporary horizontal gap without saving it to the project.
  const raw = positions(), source = raw.get(sourceId);
  const x = source.x + 234;
  const loopX = x + (ids.clamp ? 468 : 234);
  // Clamp needs a third row of constants and its own column.
  const groupHeight = ids.clamp ? 356 : 224;
  let y = source.y;
  const occupied = [];
  const avoid = (left, top, width, height) => {
    if (left + width + 24 > x && left < loopX + 174 + 24)
      occupied.push({top, bottom:top + height});
  };
  for (const n of nodes()) {
    const p = raw.get(n.id);
    avoid(p.x, p.y, 174, height(n));
  }
  for (const p of annotationItems()) avoid(p.x, p.y, 216, 136);
  for (const {top,bottom} of occupied.sort((a,b) => a.top - b.top)) {
    if (y + groupHeight + 32 <= top) break;
    y = Math.max(y, bottom + 32);
  }
  // Keep auto-placed nodes still when adding dependencies to this graph.
  // Merge coordinates into custom metadata and retain orphaned entries.
  const saved = new Map(Object.entries(project.layout.onm3?.[layoutKey()] || {}));
  for (const [id, point] of raw) saved.set(id, {...saved.get(id), ...point});
  return {
    ...project.layout.onm3,
    [layoutKey()]: {
      ...Object.fromEntries(saved),
      [ids.size]: {x, y},
      ...(ids.clamp ? {
        [ids.lower]: {x, y:y + 132},
        [ids.limit]: {x, y:y + 264},
        [ids.clamp]: {x:x + 234, y:y + 66},
        [ids.zero]: {x:x + 234, y:y + 198},
      } : {
        [ids.zero]: {x, y:y + 132},
      }),
      [ids.loop]: {x:loopX, y:y + (ids.clamp ? 132 : 66)},
    },
    [libraryKey(body)]: {
      state: {x:0, y:0}, i: {x:0, y:264}, array: {x:0, y:132},
      element: {x:234, y:198}, next: {x:468, y:66},
    },
  };
}

function addArraySumLoop(sourceId, limit = undefined) {
  if (composing || drag)
    throw Error(t("文字入力とドラッグを終了してください。", "Finish text composition and dragging first."));
  const bounded = limit !== undefined;
  if (bounded && (!Number.isInteger(limit) || limit < 0 || limit > 100000))
    throw Error(t("反復上限は0～100000の整数で指定してください。",
      "Enter an integer iteration limit from 0 to 100000."));
  const owner = current(), list = nodes(), byId = new Map(list.map(n => [n.id, n]));
  const source = byId.get(sourceId);
  if (!sourceId || !source || byId.size !== list.length)
    throw Error(t("配列の出力元を確認してください。", "Check the array source."));
  const links = list.reduce((sum, n) => sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  if (defs().length >= 256 || list.length + (bounded ? 6 : 3) > 1024 || links + (bounded ? 7 : 4) > 4096)
    throw Error(t("サブグラフ、ノードまたは配線の上限を超えます。",
      "The subgraph, node or wiring limit would be exceeded."));

  const ids = arrayLoopIds(bounded);
  const body = {id:ids.body, version:1, output:"next", graph:{nodes:[
    {id:"state", label:"前回の合計 / Previous sum", op:{param:{index:0, ty:"number"}}},
    {id:"i", label:"反復番号 / Iteration", op:{param:{index:1, ty:"number"}}},
    {id:"array", label:"配列 / Array", op:{param:{index:2, ty:"array"}}},
    {id:"element", label:"今回の要素 / Current element", op:"index", inputs:["array","i"]},
    {id:"next", label:"合計 / Sum", op:"add", inputs:["state","element"]},
  ]}};
  const loop = {id:ids.loop, label:"配列を積算 / Sum array", op:{for_loop:{body:ref(body)}}, inputs:[]};
  // Validate before connecting the array as an invariant input. Typed
  // vectors and tensors have different indexing contracts and are excluded.
  if (fixedLoopSource(loop, sourceId, byId) !== "array")
    throw Error(t("数値配列の出力を選んでください。", "Choose a number array output."));
  if (!bounded && Array.isArray(source.op.constant) && source.op.constant.length > 100000)
    throw Error(t("For ループの上限は100000回です。", "For loops are limited to 100000 iterations."));
  loop.inputs = [ids.clamp ?? ids.size, ids.zero, sourceId];
  const added = [
    {id:ids.size, label:"要素数 / Count", op:"size", inputs:[sourceId]},
    {id:ids.zero, label:"初期値 / Initial", op:{constant:0}},
    // Editing the accumulator's initial value must never change the trip count.
    ...(bounded ? [
      {id:ids.lower, label:"回数の下限 / Minimum count", op:{constant:0}},
      {id:ids.limit, label:"反復上限 / Iteration limit", op:{constant:limit}},
      {id:ids.clamp, label:"反復回数 / Iterations", op:"clamp", inputs:[ids.size, ids.lower, ids.limit]},
    ] : []),
    loop,
  ];
  const onm3 = arrayLoopLayout(sourceId, ids, body);
  const diagram = measureLoopDiagram(body.graph.nodes);

  // Preflight the same compact UTF-8 document that the editor submits for saving.
  const updated = {...owner, graph:{...owner.graph, nodes:[...list, ...added]}};
  const candidate = {
    ...(scope ? project : updated),
    subgraphs:[...defs().map(d => d === owner ? updated : d), body],
    layout:{...project.layout, onm3},
  };
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  change(() => {
    list.push(...added);
    defs().push(body);
    project.layout.onm3 = onm3;
    selected = new Set([loop.id]);
    expandedLoop = loop;
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  if (node(loop.id) !== loop)
    throw Error(t("ループを追加できませんでした。", "Could not add the loop."));
  fit();
  return loop.id;
}

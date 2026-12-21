// CTL-008. Two fixed array inputs are indexed at the same iteration.
// ArrayTripCount validates their actual lengths each time the graph runs.
function addPairLoop(sourceIds, shortest = false) {
  if (composing || drag)
    throw Error(t("文字入力とドラッグを終了してください。", "Finish text composition and dragging first."));
  const owner = current(), list = nodes(), byId = new Map(list.map(n => [n.id, n]));
  if (!Array.isArray(sourceIds) || sourceIds.length !== 2 ||
      sourceIds[0] === sourceIds[1] || byId.size !== list.length ||
      !sourceIds.every(id => typeof id === "string" && id && byId.has(id)))
    throw Error(t("異なる2つの配列出力を選択してください。", "Select two distinct array outputs."));
  if (typeof shortest !== "boolean")
    throw Error(t("配列の長さの扱いを確認してください。", "Check the array length policy."));
  const links = list.reduce((sum, n) => sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  if (defs().length >= 256 || list.length + 3 > 1024 || links + 6 > 4096)
    throw Error(t("サブグラフ、ノードまたは配線の上限を超えます。",
      "The subgraph, node or wiring limit would be exceeded."));

  // Share the single-array template's ID reservation and caller-depth check.
  const ids = arrayLoopIds(false);
  const body = {id:ids.body, version:1, output:"next", graph:{nodes:[
    {id:"state", label:"前回の合計 / Previous sum", op:{param:{index:0, ty:"number"}}},
    {id:"i", label:"反復番号 / Iteration", op:{param:{index:1, ty:"number"}}},
    {id:"a", label:"配列 A / Array A", op:{param:{index:2, ty:"array"}}},
    {id:"b", label:"配列 B / Array B", op:{param:{index:3, ty:"array"}}},
    {id:"left", label:"要素 A / Element A", op:"index", inputs:["a","i"]},
    {id:"right", label:"要素 B / Element B", op:"index", inputs:["b","i"]},
    {id:"product", label:"積 / Product", op:"multiply", inputs:["left","right"]},
    {id:"next", label:"積和 / Dot product", op:"add", inputs:["state","product"]},
  ]}};
  const loop = {id:ids.loop, label:"積和 / Dot product", op:{for_loop:{body:ref(body)}}, inputs:[]};
  for (const id of sourceIds) {
    if (fixedLoopSource(loop, id, byId) !== "array")
      throw Error(t("数値配列を2つ選択してください。", "Choose two number arrays."));
  }
  const tooLong = sourceIds.map(id => {
    const value = byId.get(id).op.constant;
    return Array.isArray(value) && value.length > 100000;
  });
  if (shortest ? tooLong.every(Boolean) : tooLong.some(Boolean))
    throw Error(t("For ループの上限は100000回です。", "For loops are limited to 100000 iterations."));
  loop.inputs = [ids.size, ids.zero, ...sourceIds];
  const added = [
    {id:ids.size, label:"反復回数 / Iteration count", op:{array_trip_count:{shortest}}, inputs:[...sourceIds]},
    {id:ids.zero, label:"初期値 / Initial", op:{constant:0}},
    loop,
  ];

  const raw = positions();
  const [a,b] = sourceIds;
  const anchor = raw.get(a).x >= raw.get(b).x ? a : b;
  const onm3 = arrayLoopLayout(anchor, ids, body);
  onm3[libraryKey(body)] = {
    state:{x:0,y:0}, a:{x:0,y:132}, i:{x:0,y:264}, b:{x:0,y:396},
    left:{x:234,y:198}, right:{x:234,y:330}, product:{x:468,y:264}, next:{x:702,y:132},
  };
  const diagram = measureLoopDiagram(body.graph.nodes);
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
    throw Error(t("積和ループを追加できませんでした。", "Could not add the dot product loop."));
  fit();
  return loop.id;
}

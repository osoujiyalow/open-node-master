// A new node must not accidentally resolve a missing wire, output, or layout entry.
function innerNodeId(loop, body, kind, saved) {
  const reserved = new Set([body.output, body.stop, ...(body.exports || []), ...Object.keys(saved)]);
  for (const n of body.graph.nodes) {
    reserved.add(n.id);
    for (const id of [...(n.inputs || []), ...(n.after || [])]) reserved.add(id);
  }
  for (const n of nodes()) {
    if (n.inputs?.[0] !== loop.id || !n.op.collect) continue;
    reserved.add(n.op.collect.value);
    reserved.add(n.op.collect.accept);
  }
  for (const key of Object.keys(project.layout.wireRoutes?.[libraryKey(body)] || {})) {
    try {
      const edge = JSON.parse(key);
      if (Array.isArray(edge)) {
        reserved.add(edge[0]);
        reserved.add(edge[1]);
      }
    } catch { /* Preserve opaque route keys. */ }
  }
  let i = 1;
  while (reserved.has(kind + i)) ++i;
  return kind + i;
}

// Automatic body positions are nonnegative. Place the new card in the first
// free slot to their left without materializing or moving any other position.
function innerNodePosition(body, saved, added) {
  const x = -234, occupied = [];
  function include(p, width, h) {
    if (Number.isFinite(p?.x) && Number.isFinite(p?.y) &&
        p.x + width + 24 > x && p.x < x + 174 + 24)
      occupied.push({top:p.y, bottom:p.y + h});
  }
  for (const n of body.graph.nodes) include(saved[n.id], 174, height(n));
  const notes = project.layout.annotations?.[libraryKey(body)];
  if (Array.isArray(notes)) for (const note of notes) include(note, 216, 136);
  let y = 0;
  const h = height(added);
  for (const slot of occupied.sort((a, b) => a.top - b.top)) {
    if (y + h + 40 <= slot.top) break;
    y = Math.max(y, slot.bottom + 40);
  }
  return {x, y};
}

function addInnerNode(loop, body, kind, drop) {
  if (wire || composing || drag)
    throw Error(t("親画面の配線、文字入力、ドラッグを終了してください。",
      "Finish parent wiring, text composition and dragging first."));
  if (!canEditInnerLoop(loop, body))
    throw Error(t("共有されていないループを展開し直してください。",
      "Expand an unshared loop again."));
  const defaults = new Map([
    ["constant", 0], ["bool_constant", false], ["text_constant", ""], ["array_constant", []],
  ]);
  if (!defaults.has(kind) && (!items.has(kind) || !loopTargetTypes({op:kind})))
    throw Error(t("このノードは本体の編集画面で追加してください。",
      "Add this node in the loop body editor."));

  const list = body.graph.nodes;
  const unique = group => new Set(group.map(n => n.id)).size === group.length;
  if (!unique(nodes()) || !unique(list))
    throw Error(t("ノード ID の重複を解消してください。", "Resolve duplicate node IDs first."));
  const links = list.reduce((sum, n) =>
    sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  if (list.length >= 1024 || links > 4096)
    throw Error(t("ノード数または配線数の上限を超えます。",
      "The node or wiring limit would be exceeded."));

  const key = libraryKey(body);
  const positions = project.layout.onm3 ?? {};
  const saved = positions[key] ?? {};
  if ([positions, saved].some(p => typeof p !== "object" || Array.isArray(p)))
    throw Error(t("配置情報を確認してください。", "Check the layout data."));
  const layouts = project.layout.loopPositions, compact = layouts?.[key];
  if (drop && [layouts, compact].some(p => p !== undefined &&
      (!p || typeof p !== "object" || Array.isArray(p))))
    throw Error(t("枠内の配置情報を確認してください。", "Check the frame layout data."));
  const id = innerNodeId(loop, body, kind, {...saved, ...compact});
  const operation = defaults.has(kind) ? {constant:defaults.get(kind)} : kind;
  const added = {id, op:operation, inputs:[]};
  const onm3 = {...positions, [key]:{...saved, [id]:innerNodePosition(body, saved, added)}};
  const next = [...list, added];
  const updated = {...body, graph:{...body.graph, nodes:next}};
  const diagram = measureLoopDiagram(next);
  const layout = {...project.layout, onm3};
  if (drop) {
    // Validate the new grid, whose row count and card height may change.
    // A busy drop location falls back to the automatic free slot.
    const {w,h,width,height} = diagram;
    const x = Math.max(9, Math.min(w - width - 9, Math.round(drop.x - width / 2)));
    const y = Math.max(4, Math.min(h - height - 4, Math.round(drop.y - height / 2)));
    if (innerPositions(body, diagram, {child:added, x, y}))
      layout.loopPositions = {...layouts, [key]:{...compact, [id]:{x,y}}};
  }
  const candidate = {...project, layout,
    subgraphs:defs().map(d => d === body ? updated : d)};
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));

  change(() => {
    list.push(added);
    project.layout = layout;
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  if (!drop) fit();
  return id;
}

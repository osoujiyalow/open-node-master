// History records the updated f64 state of a directly connected For loop.
// A While loop or a For with an array state cannot supply this output.
function canShowLoopHistory(n) {
  if (scope || !n?.op?.for_loop || node(n.id) !== n) return false;
  const body = lookup(n.op.for_loop.body);
  if (!body) return false;
  const args = params(body), inputs = n.inputs || [];
  if (args.length < 2 || inputs.length !== args.length ||
      args.some((p, i) => p.op.param.index !== i || p.inputs?.length) ||
      args[0].op.param.ty !== "number" || args[1].op.param.ty !== "number" ||
      inputs.some(id => !id || id === n.id || !node(id))) return false;
  try {
    return typeOf(current(), inputs[0]) === "number" &&
      typeOf(current(), inputs[1]) === "number" &&
      typeOf(body, body.output) === "number";
  } catch {
    return false;
  }
}

// Reuse this ID reservation for count constants and history displays.
// In particular, don't repair an unrelated dangling wire by accident.
function loopNodeIdFactory() {
  const d = current(), key = layoutKey();
  const reserved = new Set([d.output, d.stop, ...(d.exports || []),
    ...Object.keys(project.layout.onm3?.[key] || {})]);
  for (const n of nodes()) {
    reserved.add(n.id);
    for (const id of [...(n.inputs || []), ...(n.after || [])]) reserved.add(id);
  }
  for (const route of Object.keys(project.layout.wireRoutes?.[key] || {})) {
    try {
      const edge = JSON.parse(route);
      if (Array.isArray(edge)) {
        reserved.add(edge[0]);
        reserved.add(edge[1]);
      }
    } catch { /* Leave opaque layout keys untouched. */ }
  }
  function fresh(prefix) {
    let i = 1;
    while (reserved.has(prefix + i)) i++;
    return prefix + i;
  }
  return fresh;
}

function loopHistoryIds() {
  const fresh = loopNodeIdFactory();
  return {history:fresh("history"), collect:fresh("collect"), display:fresh("display")};
}

function loopHistoryLayout(anchor, added) {
  const raw = positions(), origin = raw.get(anchor.id);
  const x = origin.x + 234, right = x + (added.length - 1) * 234 + 174;
  let y = origin.y;
  const occupied = [];
  function include(left, top, width, h) {
    if (left + width + 24 > x && left < right + 24)
      occupied.push({top, bottom:top + h});
  }
  const saved = new Map(Object.entries(project.layout.onm3?.[layoutKey()] || {}));
  for (const n of nodes()) {
    const p = raw.get(n.id);
    include(p.x, p.y, 174, height(n));
    // Pin the current automatic layout without persisting any expansion gap.
    saved.set(n.id, {...saved.get(n.id), ...p});
  }
  for (const note of annotationItems()) include(note.x, note.y, 216, 136);
  const h = Math.max(...added.map(height));
  for (const block of occupied.sort((a,b) => a.top - b.top)) {
    if (y + h + 32 <= block.top) break;
    y = Math.max(y, block.bottom + 32);
  }
  added.forEach((n, i) => saved.set(n.id, {x:x + 234 * i, y}));
  return {...project.layout.onm3, [layoutKey()]:Object.fromEntries(saved)};
}

function planLoopHistory(n) {
  if (composing || drag)
    throw Error(t("文字入力とドラッグを終了してください。", "Finish text composition and dragging first."));
  if (!canShowLoopHistory(n))
    throw Error(t("数値を返す For ループを選択してください。",
      "Choose a For loop with a numeric result."));
  const list = nodes(), owner = current();
  if (new Set(list.map(item => item.id)).size !== list.length)
    throw Error(t("ノード ID の重複を解消してください。", "Resolve duplicate node IDs first."));

  // Prefer any already displayed history, even if the first history has no display.
  const histories = list.filter(item => op(item) === "history" &&
    item.inputs?.length === 1 && item.inputs[0] === n.id);
  const ids = new Set(histories.map(item => item.id));
  const existing = list.find(item => op(item) === "display" &&
    item.inputs?.length === 1 && ids.has(item.inputs[0]));
  if (existing) return {existing};

  const fresh = loopHistoryIds();
  const history = histories[0] || {
    id:fresh.history, label:"反復履歴 / Iteration history", op:"history", inputs:[n.id],
  };
  const display = {id:fresh.display, label:"反復ごとの値 / Values by iteration",
    op:"display", inputs:[history.id]};
  const added = histories.length ? [display] : [history, display];
  const links = list.reduce((sum, item) =>
    sum + (item.inputs?.length || 0) + (item.after?.length || 0), 0);
  if (list.length + added.length > 1024 || links + added.length > 4096)
    throw Error(t("ノード数または配線数の上限を超えます。", "The node or wiring limit would be exceeded."));
  const onm3 = loopHistoryLayout(histories[0] || n, added);
  const updated = {...owner, graph:{...owner.graph, nodes:[...list, ...added]}};
  const candidate = {
    ...(scope ? project : updated),
    subgraphs:defs().map(d => d === owner ? updated : d),
    layout:{...project.layout, onm3},
  };
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  return {added, display, onm3};
}

function showLoopHistory(n) {
  const {existing, added, display, onm3} = planLoopHistory(n);
  if (existing) {
    selected = new Set([existing.id]);
    wire = null;
    draw();
    inspect();
    renderTree();
    fit();
    return existing.id;
  }

  change(() => {
    nodes().push(...added);
    project.layout.onm3 = onm3;
    selected = new Set([display.id]);
  });
  if (node(display.id) !== display)
    throw Error(t("履歴を追加できませんでした。", "Could not add the history display."));
  fit();
  return display.id;
}

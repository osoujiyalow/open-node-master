// CTL-003. Create two fresh leaf definitions and a complete example in one edit.
async function addBranchStarter(kind, x, y) {
  if (!isBranch(kind) || composing || drag || wire || $("caseFrame") ||
      document.querySelector("dialog[open]"))
    throw Error(t("編集中の操作を終了してください。", "Finish the current edit first."));
  const owner = current(), list = nodes(), key = layoutKey();
  const links = list.reduce((sum, n) => sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  if (defs().length + 2 > 256 || list.length + 3 > 1024 || links + 2 > 4096)
    throw Error(t("サブグラフ、ノードまたは配線の上限を超えます。",
      "The subgraph, node or wiring limit would be exceeded."));
  if (new Set(list.map(n => n.id)).size !== list.length || (scope && owner === project))
    throw Error(t("グラフとノード ID を確認してください。", "Check the graph and node IDs."));
  libraryIndex(defs()); // Reject ambiguous definitions, including the editing scope.
  const layout = project.layout.onm3;
  const saved = layout?.[key];
  for (const entries of [layout, saved])
    if (entries != null && (typeof entries !== "object" || Array.isArray(entries)))
      throw Error(t("ノードの配置情報を確認してください。", "Check the node layout."));

  // Do not resolve unrelated dangling wires, routes, outputs or graph references.
  const reserved = new Set([owner.output, owner.stop, ...(owner.exports || []), ...Object.keys(saved || {})]);
  for (const n of list) {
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
    } catch { /* Unknown route formats are preserved. */ }
  }
  const names = new Set(defs().map(d => d.id)), callers = new Map();
  for (const graph of [project, ...defs()]) {
    for (const n of graph.graph.nodes) {
      for (const target of graphTargets(n.op)) {
        names.add(target.id);
        if (!scope || graph === project) continue;
        const callee = libraryKey(target);
        if (!callers.has(callee)) callers.set(callee, new Set());
        callers.get(callee).add(libraryKey(graph));
      }
    }
  }
  // Include all caller paths of a shared definition. Each new leaf adds one level.
  let level = new Set(scope ? [key] : []);
  for (let depth = 2; level.size; depth++) {
    if (depth > 32)
      throw Error(t("サブグラフの循環または32段を超える入れ子です。",
        "A subgraph cycle or nesting beyond 32 levels was detected."));
    const parents = new Set();
    for (const id of level)
      for (const caller of callers.get(id) || []) parents.add(caller);
    level = parents;
  }
  function fresh(prefix) {
    for (let i = 1; ; i++) {
      const id = prefix + i, location = debugKey(debugGraph(), id);
      if (!reserved.has(id) && !dbg.breaks.has(location) && !dbg.probes.has(location)) return id;
    }
  }
  function leaf(prefix, value) {
    for (let i = 1; ; i++) {
      const id = prefix + i, target = libraryKey({id, version:1});
      if (names.has(id) || ["onm3", "wireRoutes", "annotations"].some(field =>
        Object.hasOwn(project.layout[field] || {}, target))) continue;
      return {id, version:1, output:"value", graph:{nodes:[{id:"value", op:{constant:value}}]}};
    }
  }
  const one = leaf("branchOne", 1), zero = leaf("branchZero", 0);
  const text = kind === "text_branch";
  const selector = {id:fresh("constant"), op:{constant:text ? "測定開始" : true}};
  const operation = text ? {text_branch:{
    arms:{"測定開始":ref(one), Start:ref(one), "停止":ref(zero), Stop:ref(zero)},
    default:ref(zero),
  }} : {branch:{when_true:ref(one), when_false:ref(zero)}};
  const branch = {id:fresh(kind), op:operation, inputs:[selector.id]};
  const added = [selector, branch, {id:fresh("display"), op:"display", inputs:[branch.id]}];

  const raw = positions();
  if (x === undefined && y === undefined) { x = 234; y = 0; }
  if (!Number.isFinite(x) || !Number.isFinite(y))
    throw Error(t("配置位置を確認してください。", "Check the drop position."));
  ({x, y} = storedLoopPoint(x, y, raw));
  const occupied = [];
  function avoid(point, width, h) {
    if (point.x + width + 24 > x - 234 && point.x < x + 234 + 174 + 24)
      occupied.push({top:point.y, bottom:point.y + h});
  }
  for (const n of list) avoid(raw.get(n.id), 174, height(n));
  for (const note of annotationItems()) avoid(note, 216, 136);
  for (const slot of occupied.sort((a, b) => a.top - b.top)) {
    if (y + 92 + 40 <= slot.top) break;
    y = Math.max(y, slot.bottom + 40);
  }
  const points = new Map(Object.entries(saved || {}));
  for (const [id, p] of raw) points.set(id, {...points.get(id), ...p});
  added.forEach((n, i) => points.set(n.id, {x:x + (i - 1) * 234, y}));
  const onm3 = {...layout, [key]:Object.fromEntries(points)};
  const updated = {...owner, graph:{...owner.graph, nodes:[...list, ...added]}};
  const candidate = {
    ...(scope ? project : updated),
    subgraphs:[...defs().map(d => d === owner ? updated : d), one, zero],
    layout:{...project.layout, onm3},
  };
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  // The Rust encoder may use more bytes than JS for integral f64 values.
  // It also checks duplicate graph and node IDs in the detached draft.
  const original = project, before = str(project);
  await encodeProject(candidate);
  if (project !== original || current() !== owner || list !== nodes() ||
      before !== str(project) || composing || drag || wire || $("caseFrame") ||
      document.querySelector("dialog[open]"))
    throw Error(t("編集中の図が変わりました。もう一度追加してください。",
      "The active diagram changed. Add the branch again."));
  change(() => {
    list.push(...added);
    defs().push(one, zero);
    project.layout.onm3 = onm3;
    selected = new Set([branch.id]);
    expandedLoop = null;
  });
  if (node(branch.id) !== branch)
    throw Error(t("分岐を追加できませんでした。", "Could not add the branch."));
  fit();
  return branch.id;
}

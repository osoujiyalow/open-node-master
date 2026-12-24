// Collect the candidates once if a dialog lists all removable children.
// Never use this snapshot to authorize a later deletion.
function removableInnerNodes(loop, body) {
  const result = new Set();
  if (scope || composing || drag || wire || dbg.worker || !loop || !body) return result;
  try {
    if (fixedLoopBody(loop) !== body) return result;
  } catch {
    // Shared bodies, ambiguous definitions and stale views are read-only here.
    return result;
  }
  const list = body.graph.nodes;
  const unique = group => new Set(group.map(n => n.id)).size === group.length;
  if (!unique(nodes()) || !unique(list)) return result;
  const key = libraryKey(body);
  const positions = project.layout.onm3?.[key];
  if (positions != null && (typeof positions !== "object" || Array.isArray(positions))) return result;

  const used = new Set([body.output, body.stop, ...(body.exports || [])]);
  for (const n of list) {
    for (const id of [...(n.inputs || []), ...(n.after || [])]) used.add(id);
  }
  for (const n of nodes()) {
    if (n.inputs?.[0] !== loop.id || !n.op.collect) continue;
    used.add(n.op.collect.accept);
    used.add(n.op.collect.value);
  }
  // Protect both endpoints even when the manual route is currently orphaned.
  for (const route of Object.keys(project.layout.wireRoutes?.[key] || {})) {
    try {
      const edge = JSON.parse(route);
      if (Array.isArray(edge)) {
        used.add(edge[0]);
        used.add(edge[1]);
      }
    } catch { /* Opaque keys have no known endpoints. */ }
  }
  if (dbg.at?.graph && same(body, dbg.at.graph)) used.add(dbg.at.id);
  for (const edge of dbg.edges) {
    const [graph, version, endpoints] = JSON.parse(edge);
    if (graph === body.id && version === body.version && Array.isArray(endpoints))
      for (const id of endpoints) used.add(id);
  }
  for (const n of list) {
    if (!n.id || used.has(n.id) || n.inputs?.some(Boolean) || n.after?.length) continue;
    const literal = op(n) === "constant" &&
      (Number.isFinite(n.op.constant) || ["boolean", "string"].includes(typeof n.op.constant) ||
       (Array.isArray(n.op.constant) && n.op.constant.every(Number.isFinite)));
    if (!loopTargetTypes(n) && !literal) continue;
    const location = debugKey(body, n.id);
    if (!dbg.breaks.has(location) && !dbg.probes.has(location) && !dbg.values.has(location))
      result.add(n);
  }
  return result;
}

function canRemoveInnerNode(loop, body, child) {
  return removableInnerNodes(loop, body).has(child);
}

function removeInnerNode(loop, body, child) {
  if (!canRemoveInnerNode(loop, body, child))
    throw Error(t("未接続で使用していないノードを選び直してください。",
      "Choose an unconnected, unused node again."));
  const next = body.graph.nodes.filter(n => n !== child);
  const saved = project.layout.onm3?.[libraryKey(body)];
  const diagram = measureLoopDiagram(next);
  change(() => {
    body.graph.nodes = next;
    if (saved) delete saved[child.id];
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  fit();
}

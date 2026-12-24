// The debugger aggregates by definition and input slot. Only a private
// call chain identifies one enclosing loop for those observations.
const innerTransferHints = new Map();
function innerCountHints(key) {
  return innerTransferHints.get(key) || [];
}

function paintInnerCounts() {
  innerTransferHints.clear();
  const paths = $("nodes").querySelectorAll(".inlineLoop .loopDiagramStage > svg > path");
  if (!paths.length) return;
  const loop = expandedLoop;
  let graph;
  if (dbg.open && dbg.transferCounts.size && loop && node(loop.id) === loop &&
      (loop.op.for_loop || loop.op.while_loop)) {
    const body = frameTarget(loop, 0);
    if (body && ownsLoopBody(loop, body)) graph = ref(body);
  }
  for (const path of paths) {
    const {source, target} = path.dataset, index = Number(path.dataset.index);
    const count = graph && !path.classList.contains("order") && Number.isInteger(index) && index >= 0 &&
      dbg.transferCounts.get(debugKey(graph, [source, target, index]));
    const label = paintTransferPath(path, index, count);
    if (!label) continue;
    const key = debugKey(graph, target);
    if (!innerTransferHints.has(key)) innerTransferHints.set(key, []);
    innerTransferHints.get(key).push(label);
  }
}

// The trailing fixed argument is the only removable port. Earlier arguments,
// including the state and iteration index, keep their IDs and positions.
function removableLoopInput(loop) {
  if (composing || wire || drag || dbg.worker || !loopExpanded(loop)) return null;
  const kind = op(loop);
  if (!["for_loop", "while_loop"].includes(kind) || node(loop.id) !== loop) return null;
  const body = lookup(loop.op[kind].body);
  if (!body) return null;
  const args = params(body), inputs = loop.inputs;
  // For consumes a count pin. While supplies the iteration index internally.
  const offset = kind === "while_loop" ? 1 : 0;
  const sources = new Set(nodes().map(n => n.id));
  if (args.length < 3 || args[1].op.param.ty !== "number" ||
      args.some((p, i) => p.op.param.index !== i || p.inputs?.length) ||
      !Array.isArray(inputs) || inputs.length + offset !== args.length ||
      Array.from(inputs).some(id => !id || id === loop.id || !sources.has(id))) return null;
  const param = args.at(-1), id = param.id;
  if (!removableInnerNodes(loop, body, param).has(param)) return null;
  const key = libraryKey(body);
  const saved = project.layout.onm3?.[key];
  const routes = project.layout.wireRoutes;
  for (const map of [project.layout.onm3, saved, routes, routes?.[key], routes?.[layoutKey()]])
    if (map !== undefined && (!map || typeof map !== "object" || Array.isArray(map))) return null;
  // Do not orphan a manual path in an incomplete body, or silently reactivate
  // a different source's path if the same pin is later added again.
  for (const edge of Object.keys(routes?.[key] || {})) {
    const tuple = JSON.parse(edge);
    if (!Array.isArray(tuple) || tuple[0] === id || tuple[1] === id) return null;
  }
  const pin = inputs.length - 1;
  for (const edge of Object.keys(routes?.[layoutKey()] || {})) {
    const tuple = JSON.parse(edge);
    if (!Array.isArray(tuple)) return null;
    if (tuple[1] === loop.id && tuple[2] === pin &&
        edge !== str([inputs[pin], loop.id, pin])) return null;
  }

  return {body, param, saved};
}

function canRemoveLoopInput(loop) {
  try { return !!removableLoopInput(loop); }
  catch { return false; }
}

function removeLoopInput(loop) {
  let candidate;
  try { candidate = removableLoopInput(loop); }
  catch { candidate = null; }
  if (job || !candidate)
    throw Error(t("共有されていないループで、未使用の末尾の固定入力を選んでください。",
      "Choose an unused trailing fixed input on an unshared loop."));
  const {body, param, saved} = candidate;
  const next = body.graph.nodes.filter(n => n !== param);
  const diagram = measureLoopDiagram(next);
  change(() => {
    // change() prunes the exact removed parent route, including fan-out.
    loop.inputs.pop();
    body.graph.nodes = next;
    if (saved) delete saved[param.id];
    selected = new Set([loop.id]);
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  fit();
  return param.id;
}

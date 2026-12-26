// Keep compact frame coordinates separate from the full subgraph canvas.
// Links and pins read the same block objects as the node buttons.
function innerPositions(body, diagram, override) {
  const {columns, w, h, width, height} = diagram;
  const saved = !override?.reset && project.layout.loopPositions?.[libraryKey(body)];
  const cells = new Map();
  const proposed = [];
  let valid = true;
  for (const column of columns) {
    column.forEach((block, row) => {
      block.x = Math.round((block.col + 0.5) * w / columns.length - width / 2);
      block.y = Math.round((row + 0.5) * h / column.length);
      const id = block.child.id;
      const p = override?.child === block.child ? override :
        saved && Object.hasOwn(saved, id) ? saved[id] : null;
      const x = p ? p.x : block.x, y = p ? p.y : block.y - height / 2;
      if (!Number.isInteger(x) || !Number.isInteger(y) ||
          x < 9 || x + width > w - 9 || y < 4 || y + height > h - 4) valid = false;
      if (!valid) return;
      const a = Math.floor(x / (width + 10)), b = Math.floor(y / (height + 10));
      for (let i = a - 1; i <= a + 1; i++) for (let j = b - 1; j <= b + 1; j++) {
        const near = cells.get(i + "/" + j);
        if (near && Math.abs(x - near.x) < width + 10 && Math.abs(y - near.y) < height + 10)
          valid = false;
      }
      cells.set(a + "/" + b, {x,y});
      proposed.push({block, x, y});
    });
  }
  // After a structure edit, prefer a readable automatic diagram to a partial
  // layout with overlaps. The stored coordinates remain available to Undo.
  if (!valid) return false;
  for (const {block, x, y} of proposed) {
    block.x = x;
    block.y = y + height / 2;
  }
  return true;
}

function compactDiagram(owner, list) {
  return isBranch(op(owner)) || owner.op.sequence
    ? measureRegionDiagram(list, !!owner.op.sequence) : measureLoopDiagram(list);
}

function moveInnerBlock(loop, body, child, x, y) {
  if (composing || wire || drag || job || dbg.worker || node(loop.id) !== loop ||
      !canEditRegionBody(loop, body) || !body.graph.nodes.includes(child) ||
      document.querySelector("dialog[open]")) return;
  const key = libraryKey(body), all = project.layout.loopPositions;
  const saved = all?.[key];
  for (const entries of [all, saved]) {
    if (entries !== undefined && (!entries || typeof entries !== "object" || Array.isArray(entries))) {
      fail(t("枠内の配置情報を確認してください。", "Check the frame layout data."));
      return;
    }
  }
  const region = isBranch(op(loop)) || loop.op.sequence;
  const diagram = compactDiagram(loop, body.graph.nodes);
  const prior = innerPositions(body, diagram);
  const block = diagram.columns.flat().find(b => b.child === child);
  if (!block) return;
  x = Math.round(x);
  y = Math.round(y);
  if (x === block.x && y === block.y - diagram.height / 2) return;
  if (!innerPositions(body, diagram, {child, x, y, reset: !prior})) {
    $("hint").textContent = t("枠内の空いている場所に移動してください。", "Move to an empty area inside the frame.");
    return;
  }
  const viewport = region ? ".branchStage" : ".inlineLoop > .loopDiagram";
  const view = $("nodes").querySelector(viewport);
  const scroll = view && [view.scrollLeft, view.scrollTop];
  change(() => {
    project.layout.loopPositions = {...all, [key]:{...(prior ? saved : {}), [child.id]:{x,y}}};
  });
  if (scroll && displayedRegionBody(loop) === body)
    $("nodes").querySelector(viewport)?.scrollTo(...scroll);
  focusInnerTarget(loop, body, child);
}

function pruneInnerPositions(before) {
  const all = project.layout.loopPositions;
  if (!all || typeof all !== "object" || Array.isArray(all)) return;
  const current = new Map(defs().map(body => [libraryKey(body), body]));
  for (const old of before.subgraphs || []) {
    const key = libraryKey(old), saved = all[key];
    if (!saved || typeof saved !== "object" || Array.isArray(saved)) continue;
    const ids = new Set(current.get(key)?.graph.nodes.map(n => n.id));
    for (const n of old.graph.nodes) if (!ids.has(n.id)) delete saved[n.id];
    if (!Object.keys(saved).length) delete all[key];
  }
  if (!Object.keys(all).length) delete project.layout.loopPositions;
}

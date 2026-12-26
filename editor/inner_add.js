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
  if (!canEditRegionBody(loop, body))
    throw Error(t("共有されていない枠を展開し直してください。",
      "Expand an unshared region again."));
  const defaults = new Map([
    ["constant", 0], ["bool_constant", false], ["text_constant", ""], ["array_constant", []],
  ]);
  if (!defaults.has(kind) && (!items.has(kind) || !loopTargetTypes({op:kind})))
    throw Error(t("このノードは本体の編集画面で追加してください。",
      "Add this node in the body editor."));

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
  const layout = {...project.layout, onm3};
  if (drop) {
    // Validate the new grid, whose row count and card height may change.
    // A busy drop location falls back to the automatic free slot.
    const diagram = compactDiagram(loop, next);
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

  changeRegionBody(loop, body, next, () => {
    list.push(added);
    project.layout = layout;
  }, !drop);
  return id;
}

// Consume even rejected drops so the parent canvas never adds the node.
function bindInnerDrop(view, owner, body, editable) {
  const region = isBranch(op(owner)) || owner.op.sequence;
  view.ondrop = e => {
    e.preventDefault();
    e.stopPropagation();
    const kind = e.dataTransfer?.getData("application/onm");
    if (!items.has(kind) || composing || drag || wire || job || dbg.worker ||
        !view.isConnected || view.closest(".choosingInnerWire") || view.querySelector(".choosingInnerWire") ||
        document.querySelector("dialog[open],.innerMovePreview,.innerDragPreview") ||
        !body || displayedRegionBody(owner) !== body) return;
    if (!editable || !canEditRegionBody(owner, body)) {
      $("hint").textContent = t("枠の参照先を確認し、定義を開いて編集してください。",
        "Check region references and open the definition to edit it.");
      return;
    }
    if (kind !== "constant" && !loopTargetTypes({op:kind})) {
      if (region) {
        $("hint").textContent = t("このノードは定義を開いて追加してください。",
          "Open the definition to add this node.");
      } else {
        openFrame(owner);
        if (current() === body) add(kind);
      }
      return;
    }

    // Measure the content rather than its viewport to include scroll and zoom.
    const stage = view.querySelector(region ? ".branchDiagram" : ".loopDiagramStage") || view;
    const point = innerPoint(stage, e);
    if (point) placeInnerNode(view, owner, body, kind, point);
  };
}

function innerPoint(stage, e) {
  const rect = stage.getBoundingClientRect();
  if (!rect.width || !rect.height) return null;
  return {
    x: (e.clientX - rect.left) * stage.offsetWidth / rect.width,
    y: (e.clientY - rect.top) * stage.offsetHeight / rect.height,
  };
}

function placeInnerNode(view, owner, body, kind, point) {
  const region = isBranch(op(owner)) || owner.op.sequence;
  const scroll = [view.scrollLeft, view.scrollTop];
  try {
    const id = addInnerNode(owner, body, kind, point);
    const next = $("nodes").querySelector(region ? ".branchStage" : ".inlineLoop > .loopDiagram");
    if (!next || displayedRegionBody(owner) !== body) return;
    next.scrollTo(...scroll);
    const added = Array.from(next.querySelectorAll(".loopBodyNode,.branchBodyNode"))
      .find(b => b.dataset.bodyId === id);
    added?.focus({preventScroll:true});
    added?.scrollIntoView({block:"nearest", inline:"nearest"});
  } catch (err) {
    $("hint").textContent = err.message;
  }
}

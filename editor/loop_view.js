// Transient presentation only. Keep raw positions for editing, persistence,
// copying and alignment. A graph change must not expand an unrelated ID.
let expandedLoop = null;
let inlineSize = {w:540, h:310};
function loopExpanded(n) {
  return !!n && n === expandedLoop;
}
function viewWidth(n) {
  return loopExpanded(n) ? inlineSize.w : 174;
}
function viewHeight(n) {
  return loopExpanded(n) ? Math.max(inlineSize.h, height(n) + (n.op.for_loop || n.op.while_loop ? 180 : 70)) : height(n);
}
function viewPositions() {
  const m = positions();
  if (!expandedLoop) return m;
  const n = expandedLoop;
  const pivot = m.get(n.id);
  if (!pivot || node(n.id) !== n || (!isBranch(op(n)) && !n.op.case && !n.op.enum_case && !n.op.sequence && (!n.op[op(n)]?.body || !lookup(n.op[op(n)].body)))) {
    expandedLoop = null;
    return m;
  }
  // Open a gap after this column, and below the expanded node in its column.
  for (const [id, p] of m) {
    if (id === n.id) continue;
    if (p.x >= pivot.x + 174) m.set(id, {x:p.x + viewWidth(n) - 174, y:p.y});
    else if (p.x + 174 > pivot.x && p.y > pivot.y)
      m.set(id, {x:p.x, y:p.y + viewHeight(n) - height(n)});
  }
  return m;
}

function expandedLoopSize(body) {
  const diagram = measureLoopDiagram(body.graph.nodes);
  return {w: Math.min(960, diagram.w + 168), h: Math.min(560, diagram.h + 74)};
}

function loopToggle(card, header, n) {
  const k = op(n);
  const branch = isBranch(k);
  const isCase = k === "case" || k === "enum_case";
  const isSequence = k === "sequence";
  if (!branch && !isSequence && !isCase && k !== "for_loop" && k !== "while_loop") return;
  const body = branch || isCase || isSequence ? null : lookup(n.op[k].body);
  if (!branch && !isSequence && !isCase && !body) return;
  const open = loopExpanded(n);
  const toggle = button(header, open ? "−" : "+", () => {
    if (composing || drag) return;
    expandedLoop = open ? null : n;
    if (expandedLoop && branch) inlineSize = {w:620, h:340};
    else if (expandedLoop && isSequence) inlineSize = { w:650, h:270 };
    else if (expandedLoop && isCase) inlineSize = { w:470, h:246 };
    else if (expandedLoop) inlineSize = expandedLoopSize(body);
    wire = null;
    fit();
    draw();
    const index = nodes().indexOf(n);
    $("nodes").children[index]?.querySelector(".loopExpand")?.focus({preventScroll:true});
  }, "loopExpand");
  if (isCase) toggle.classList.add("caseExpand");
  if (isSequence) toggle.classList.add("sequenceExpand");
  if (branch) toggle.classList.add("branchExpand");
  toggle.title = branch
    ? (open ? t("分岐を折り畳む", "Collapse branch") : t("親画面で分岐を展開", "Expand branch here"))
    : isSequence
    ? (open ? t("順次領域を折り畳む", "Collapse sequence") : t("親画面で順次領域を展開", "Expand sequence here"))
    : isCase
    ? (open ? t("ケースを折り畳む", "Collapse case") : t("親画面でケースを展開", "Expand case here"))
    : open ? t("ループを折り畳む","Collapse loop") : t("親画面でループを展開","Expand loop here");
  toggle.setAttribute("aria-label", toggle.title);
  toggle.setAttribute("aria-expanded", String(open));
  toggle.onpointerdown = toggle.ondblclick = e => e.stopPropagation();
  if (!open) return;
  if (branch) {
    card.classList.add("inlineBranch");
    card.style.width = viewWidth(n) + "px";
    renderInlineBranch(card, n);
    return;
  }
  if (isSequence) {
    card.classList.add("inlineSequence");
    card.style.width = viewWidth(n) + "px";
    renderInlineSequence(card, n);
    return;
  }
  if (isCase) {
    card.classList.add("inlineCase");
    card.style.width = viewWidth(n) + "px";
    renderInlineCase(card, n);
    return;
  }
  card.classList.add("inlineLoop", k === "for_loop" ? "inlineFor" : "inlineWhile");
  drawLoopInlet(card, n);
  if (wire && !scope && n.op.for_loop) drawLoopInlet(card, n, true);
  drawLoopRemoveInput(card, n, body);
  const editable = canEditInnerLoop(n, body);
  if (editable) drawInnerAdd(header, toggle, n, body);
  if (editable) drawLoopReset(header, toggle, n, body);
  drawLoopStop(card, n, body);
  if (k === "for_loop") drawLoopOutputs(card, n);
  card.style.width = viewWidth(n) + "px";
  const args = new Map(params(body).map(p => [p.op.param.index, p]));
  const usage = loopElementUsage(body);
  for (let i = 0; i < count(n); ++i) {
    const j = i + (k === "while_loop" ? 1 : 0);
    const arg = args.get(j);
    const label = j === 0 ? t("N 回数","N Count") :
      j === 1 ? t("初期値","Initial") : arg?.id || "#" + (i + 1);
    const indexed = j >= 2 && usage.arrays.has(arg);
    const caption = el(card, "span", (indexed ? "[i] " : "") + label, "loopPinLabel");
    if (indexed) caption.classList.add("indexed");
    if (j === 1) {
      caption.classList.add("loopInitial");
      el(caption, "small", t("▶ 前回値", "▶ Previous"));
    }
    caption.style.top = pinY(n,i) + "px";
    const hint = indexed ? t("配列全体と今回の要素 [i]", "Full array and current element [i]") :
      j === 1 ? t("前回値", "Previous") : null;
    caption.title = [label, hint, n.inputs?.[i] || "—"].filter(Boolean).join(" · ");
  }
  const out = el(card, "span", t("最終値","Final"), "loopPinLabel loopFinal");
  el(out, "small", t("次回値 ▶", "Next ▶"));
  out.title = t("次回値", "Next") + " · " + (body.output || "—");
  renderLoopDiagram(card, n, body, editable, usage);
  drawLoopIteration(card, n, body);
}

// Reverse the temporary gap when adding a node on the parent canvas.
// Coordinates in the extra space below the frame stay in its column.
function storedLoopPoint(x, y, raw) {
  const n = expandedLoop;
  const p = n && raw.get(n.id);
  if (!p) return {x, y};
  if (x >= p.x + viewWidth(n)) x -= viewWidth(n) - 174;
  else if (x + 174 > p.x && y > p.y) {
    x = Math.min(p.x + 173, x);
    y = Math.max(p.y + height(n) + 24, y - (viewHeight(n) - height(n)));
  }
  return {x, y};
}

// A shortcut to the existing iteration parameter, never a new parent input.
function drawLoopIteration(card, n, body) {
  const targets = card.querySelectorAll(".loopBodyNode.loopIteration");
  if (targets.length !== 1) return;
  const target = targets[0];
  const id = target.dataset.bodyId;
  if (!id || body.graph.nodes.filter(child => child.id === id).length !== 1) return;
  const jump = button(card, t("i 反復番号", "i Iteration"), e => {
    e.stopPropagation();
    if (e.defaultPrevented || composing || drag || wire || !target.isConnected ||
        !loopExpanded(n) || node(n.id) !== n || frameTarget(n, 0) !== body ||
        !diagramActive() || document.querySelector("dialog[open]")) return;
    target.click();
  }, "loopIterationButton");
  jump.type = "button";
  jump.disabled = !!wire;
  jump.title = t("反復番号を開く", "Open iteration index") + " · " + id;
  jump.setAttribute("aria-label", jump.title);
  jump.onpointerdown = jump.ondblclick = e => e.stopPropagation();
  jump.oncontextmenu = jump.ondrop = e => {
    e.preventDefault();
    e.stopPropagation();
  };
}

// Classify direct array[i] reads only. Labels, IDs and fixed numeric indices
// cannot establish a link to the iteration parameter.
function loopElementUsage(body) {
  const usage = {arrays:new Set(), elements:new Set()};
  const byId = new Map();
  const byIndex = new Map();
  for (const child of body.graph.nodes) {
    byId.set(child.id, byId.has(child.id) ? null : child);
    const index = child.op.param?.index;
    if (index !== undefined) byIndex.set(index, byIndex.has(index) ? null : child);
  }
  const iteration = byIndex.get(1);
  if (!iteration?.id || iteration.op.param.ty !== "number" || byId.get(iteration.id) !== iteration) return usage;
  for (const child of body.graph.nodes) {
    if (child.op !== "index" || child.inputs?.length !== 2 || child.inputs[1] !== iteration.id ||
        byId.get(child.id) !== child) continue;
    const array = byId.get(child.inputs[0]);
    const p = array?.op.param;
    if (array?.id && p?.ty === "array" && p.index >= 2 && byIndex.get(p.index) === array) {
      usage.arrays.add(array);
      usage.elements.add(child);
    }
  }
  return usage;
}

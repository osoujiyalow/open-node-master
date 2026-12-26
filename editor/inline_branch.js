// Preview choices are local to the node object, never serialized as inputs.
const inlineBranchSelection = new WeakMap();

const displayedBranch = new WeakMap();
function branchNavigationTarget(n) {
  if (!isBranch(op(n))) return;
  if (loopExpanded(n)) return displayedBranch.get(n)?.()?.body;
  return uniqueBranchTarget(branchTargets(n.op).find(uniqueBranchTarget));
}

function renderInlineBranch(card, n) {
  const text = n.op.text_branch, spec = text || n.op.branch;
  const keys = text ? Object.keys(text.arms) : [true, false];
  if (text) keys.push(null); // Fallback is distinct from "" and "default".
  const pageSize = 20;
  const source = node(n.inputs?.[0]);
  const selector = source?.op.constant;
  const saved = inlineBranchSelection.get(n);
  let index = saved && saved.spec === spec && saved.source === source && saved.selector === selector
    ? keys.indexOf(saved.key) : -1;
  if (index < 0) {
    if (text && typeof selector === "string")
      index = Object.hasOwn(text.arms, selector) ? keys.indexOf(selector) : keys.length - 1;
    else index = !text && selector === false ? 1 : 0;
  }

  const view = el(card, "div", undefined, "inlineBranchBody");
  view.tabIndex = -1;
  view.setAttribute("role", "group");
  view.setAttribute("aria-label", t("分岐のプレビュー", "Branch preview"));
  view.onpointerdown = e => {
    e.stopPropagation();
    if (composing) e.preventDefault();
  };
  view.onclick = view.ondblclick = view.onwheel = view.onkeydown = e => e.stopPropagation();
  view.oncontextmenu = view.ondragover = view.ondrop = e => {
    e.preventDefault();
    e.stopPropagation();
  };
  const bar = el(view, "div", undefined, "branchBar");
  const prev = button(bar, "‹", e => move(-1, e), "branchPrev");
  const choice = el(bar, "select", undefined, "branchChoice");
  choice.setAttribute("aria-label", t("表示する分岐先", "Branch to preview"));
  const next = button(bar, "›", e => move(1, e), "branchNext");
  const edit = text && button(bar, t("キー編集", "Edit key"), e => {
    const key = keys[index];
    if (!ready(e) || key === null || !shown || job || dbg.worker ||
        displayedBranch.get(n)?.()?.key !== key) return;
    // A key identifies an occurrence even when several keys share a body.
    editBranch(n, {key, current:() => loopExpanded(n) && view.isConnected &&
      !job && !dbg.worker && !drag && !wire && displayedBranch.get(n)?.()?.key === key});
  }, "branchEditKey");
  if (edit) edit.title = t("表示中のキーを分岐表で編集", "Edit the displayed key in the branch table");
  const open = button(bar, t("開く", "Open"), e => {
    if (!ready(e) || !shown || branchNavigationTarget(n) !== shown) return;
    openBranchFrame(n, shown);
  }, "branchOpen");
  for (const [b, label] of [[prev, t("前のページ", "Previous page")],
    [next, t("次のページ", "Next page")]]) {
    b.title = label;
    b.setAttribute("aria-label", label);
  }
  const stage = el(view, "div", undefined, "branchStage");
  el(view, "div", text
    ? t("表示を切り替えても実行時は配線されたキーを使います", "Execution always uses the wired key")
    : t("表示を切り替えても実行時は配線された条件を使います", "Execution always uses the wired condition"), "branchNote");
  let page = -1, shown;
  function ready(e) {
    return !composing && !drag && !wire && !e.isComposing && !e.defaultPrevented &&
      view.isConnected && node(n.id) === n && (n.op.text_branch || n.op.branch) === spec;
  }
  function target(key) {
    if (!text) return key ? spec.when_true : spec.when_false;
    return key === null ? spec.default : spec.arms[key];
  }
  function caption(key) {
    if (!text) return key ? t("真", "True") : t("偽", "False");
    if (key === null) return t("既定", "Default");
    // The clipped caption never participates in exact key matching.
    return str(key.length <= 100 ? key : key.slice(0, 99).replace(/[\uD800-\uDBFF]$/, "") + "…");
  }
  function renderChoice() {
    const at = Math.floor(index / pageSize);
    if (page !== at) {
      page = at;
      const start = page * pageSize, end = Math.min(start + pageSize, keys.length);
      choice.replaceChildren();
      for (let i = start; i < end; i++)
        choice.add(new Option((i + 1) + " · " + caption(keys[i]), String(i)));
      prev.disabled = !start;
      next.disabled = end === keys.length;
    }
    choice.value = String(index);
    const r = target(keys[index]);
    shown = uniqueBranchTarget(r);
    if (edit) edit.disabled = !shown || keys[index] === null;
    open.disabled = !shown;
    open.title = shown ? shown.id + " @" + shown.version : t("参照先が見つかりません", "Missing target");
    bar.querySelector(".loopAddNode")?.remove();
    bar.querySelector(".loopResetLayout")?.remove();
    bar.querySelector(".regionOutput")?.remove();
    stage.ondrop = null;
    stage.replaceChildren();
    stage.scrollLeft = stage.scrollTop = 0;
    if (shown) drawRegionBody(stage, bar, shown, n);
    else el(stage, "p", open.title + (r ? " · " + r.id + " @" + r.version : ""), "branchMissing");
  }
  function select(i, e) {
    if (!ready(e) || !Number.isInteger(i) || i < 0 || i >= keys.length) {
      choice.value = String(index);
      return;
    }
    index = i;
    inlineBranchSelection.set(n, {spec, source, selector, key:keys[index]});
    renderChoice();
    paintInnerObservations();
  }
  function move(delta, e) {
    select((page + delta) * pageSize, e);
    if (e.currentTarget.disabled) choice.focus({preventScroll:true});
  }
  displayedBranch.set(n, () => {
    if (!view.isConnected || node(n.id) !== n || (n.op.text_branch || n.op.branch) !== spec ||
        !shown || choice.value !== String(index) || uniqueBranchTarget(target(keys[index])) !== shown)
      return;
    return {body:shown, key:keys[index], scroll:[stage.scrollLeft, stage.scrollTop]};
  });
  choice.onchange = e => select(choice.selectedIndex < 0 ? -1 : Number(choice.value), e);
  renderChoice();
}

function measureRegionDiagram(list, sequence) {
  const {columns, links} = measureLoopDiagram(list);
  // The shorter sequence viewport fits three rows without scrolling.
  const width = sequence ? 152 : 132, height = sequence ? 44 : 56;
  const rows = Math.max(...columns.map(c => c.length));
  const w = Math.max(530, columns.length * (width + 36) + 12);
  const h = sequence ? Math.max(154, rows * (height + 10) + 8)
    : Math.max(198, rows * (height + 12) + 4);
  return {columns, links, width, height, w, h};
}

function drawRegionBody(stage, bar, definition, owner, openStep) {
  const owned = exclusivelyOwnsRegion(owner, definition);
  bindInnerDrop(stage, owner, definition, owned);
  if (owned) {
    drawInnerAdd(bar, null, owner, definition);
    drawLoopReset(bar, null, owner, definition);
  }
  const list = definition.graph.nodes;
  if (!list.length) {
    el(stage, "p", t("空の領域", "Empty region"), "branchMissing");
    return;
  }
  const diagram = measureRegionDiagram(list, !!openStep);
  innerPositions(definition, diagram);
  const {columns, links, width, height, w, h} = diagram;
  const addEditor = owned ? regionConstantEditor(owner, definition) : null;
  const pane = el(stage, "div", undefined, "branchDiagram");
  pane.style.width = w + "px";
  pane.style.height = h + "px";
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("width", w);
  svg.setAttribute("height", h);
  svg.setAttribute("aria-hidden", "true");
  pane.append(svg);
  const wireType = diagramWireTypes(definition);
  const addPins = owned && !wire ? innerPins(pane, owner, definition, wireType, bar) : null;
  for (const column of columns) column.forEach(block => {
    const child = block.child, k = op(child);
    const b = button(pane, "", e => {
      if (composing || drag || wire || e.defaultPrevented || !b.isConnected ||
          !loopExpanded(owner) || node(owner.id) !== owner ||
          !list.includes(child)) return;
      if (openStep) {
        if (!openStep() || current() !== definition) return;
      } else {
        if (!openBranchFrame(owner, definition, child.id)) return;
      }
      selected = new Set([child.id]);
      draw();
      inspect();
    }, "branchBodyNode");
    b.dataset.bodyId = child.id;
    b.style.left = block.x + "px";
    b.style.top = block.y - height / 2 + "px";
    b.style.width = width + "px";
    b.style.height = height + "px";
    addEditor?.(pane, b, child);
    addPins?.(block, width, height);
    const main = child.id === definition.output;
    const name = items.has(k) ? title(k) : k;
    const value = child.op.constant;
    const detail = k !== "constant" ? child.id : typeof value === "string" && value.length > 100
      ? brief(value.slice(0, 99).replace(/[\uD800-\uDBFF]$/, "") + "…") : brief(value);
    b.classList.toggle("branchResult", main);
    el(b, "b", (main ? t("出力 · ", "Output · ") : "") + name);
    el(b, "small", detail);
    b.title = definition.id + " @"+ definition.version + " · " + child.id + " · " + name + " · " + detail;
    b.setAttribute("aria-label", t("内部で開く · ", "Open inside · ") + b.title);
    drawMissingRegionInputs(svg, block, b, height);
    if (addPins) {
      b.style.cursor = "grab";
      bindInnerMove(b, pane, owner, definition, child);
      bindInnerKeyboard(b, owner, definition, child);
      bindInnerActions(b, owner, definition, child);
    }
    bindInnerDebug(b, owner, definition, child, owned);
    bindInnerMenu(b, owner, definition, child);
  });
  const manual = project.layout.loopPositions?.[libraryKey(definition)];
  drawDiagramLinks(svg, links, width, height, h, manual ? columns.flat() : null, wireType, definition);
}

// Debug settings belong to the exact body definition, including when several
// regions share it. Toggling them does not edit the body or select its parent.
const innerDebugBindings = new WeakMap();

// A preview can change without changing the selected parent diagram.
function displayedRegionBody(owner) {
  if (!loopExpanded(owner) || node(owner.id) !== owner) return;
  if (isBranch(op(owner))) return branchNavigationTarget(owner);
  if (owner.op.sequence) {
    const state = sequenceViews.get(owner);
    if (!state?.detail) return;
    const body = uniqueBranchTarget(state.detail);
    if (body && frameTarget(owner, state.step) === body) return body;
  } else if (owner.op.for_loop || owner.op.while_loop) return frameTarget(owner, 0);
}

function innerDebugTarget(owner, body, graph, child, id) {
  return displayedRegionBody(owner) === body && same(body, graph) &&
    uniqueBranchTarget(graph) === body && id.trim() && child.id === id &&
    debugNode(graph, id) === child && body.graph.nodes.filter(n => n.id === id).length === 1;
}

function bindInnerDebug(b, loop, body, child, owned) {
  const graph = ref(body), id = child.id;
  const hint = t("F9 停止点 · Shift+F9 プローブ", "F9 Breakpoint · Shift+F9 Probe");
  b.setAttribute("aria-keyshortcuts",
    [b.getAttribute("aria-keyshortcuts"), "F9 Shift+F9"].filter(Boolean).join(" "));
  const title = b.title + " · " + hint;
  const description = [b.getAttribute("aria-description"), hint].filter(Boolean).join(" · ");
  innerDebugBindings.set(b, {key:debugKey(graph, id), title, description, owned});
  b.addEventListener("keydown", e => {
    if (e.key !== "F9" || e.altKey || e.ctrlKey || e.metaKey || e.defaultPrevented ||
        composing || e.isComposing || e.keyCode === 229) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat || job || drag || wire || !b.isConnected || document.activeElement !== b ||
        b.matches(":active") || composingPresses.has(b) || b.closest(".choosingInnerWire") ||
        $("caseFrame") || !diagramActive() || !$("menu").hidden ||
        document.querySelector("dialog[open],.innerMovePreview,.innerDragPreview")) return;
    if (!innerDebugTarget(loop, body, graph, child, id)) return;
    debugToggle(e.shiftKey ? "probe" : "breakpoint", graph, id);
  });
}

function paintInnerDebug() {
  const at = dbg.open && (dbg.state === "paused" || dbg.state === "running") && dbg.at;
  const current = at && debugKey(at.graph, at.id);
  for (const b of $("nodes").querySelectorAll(".loopDiagramStage > .loopBodyNode, .branchDiagram > .branchBodyNode")) {
    const binding = innerDebugBindings.get(b);
    if (!binding) continue;
    const {key, title, description} = binding;
    const breakpoint = dbg.breaks.has(key), probe = dbg.probes.has(key);
    const here = binding.owned && key === current;
    b.classList.toggle("hasBreakpoint", breakpoint);
    b.classList.toggle("hasProbe", probe);
    b.classList.toggle("debugCurrent", here);
    const latest = binding.owned && probe && dbg.open && dbg.values.get(key);
    const details = [];
    if (breakpoint) details.push(t("停止点あり", "Breakpoint set"));
    if (probe) details.push(t("プローブあり", "Probe set"));
    if (here) details.push(t("現在のノード", "Current node"));
    if (latest) details.push(t("直近の値", "Latest value") + " · " + debugValue(latest.value));
    for (const hint of innerCountHints(key)) details.push(hint);
    const suffix = details.length ? "\n" + details.join(" · ") : "";
    if (b.title !== title + suffix) b.title = title + suffix;
    if (b.getAttribute("aria-description") !== description + suffix)
      b.setAttribute("aria-description", description + suffix);
  }
}

// A shared definition may have stopped in another caller. Only keep the
// parent view when the entire chain identifies one enclosing region.
function revealInnerPause(graph, id) {
  const loop = expandedLoop;
  if (!graph || !loop || $("caseFrame")) return false;
  const body = displayedRegionBody(loop);
  if (!body || !same(body, graph) || !exclusivelyOwnsRegion(loop, body)) return false;
  const key = debugKey(graph, id);
  const target = [...$("nodes").querySelectorAll(".loopBodyNode, .branchBodyNode")]
    .find(b => innerDebugBindings.get(b)?.key === key);
  const view = target?.closest(".loopDiagram, .branchStage");
  if (!view) return false;
  const rect = target.getBoundingClientRect(), bounds = view.getBoundingClientRect();
  if (rect.left < bounds.left || rect.right > bounds.right)
    view.scrollLeft += ((rect.left + rect.right) - (bounds.left + bounds.right)) / (2 * scale);
  if (rect.top < bounds.top || rect.bottom > bounds.bottom)
    view.scrollTop += ((rect.top + rect.bottom) - (bounds.top + bounds.bottom)) / (2 * scale);
  const current = target.getBoundingClientRect(), canvas = $("canvas").getBoundingClientRect();
  if (current.left < canvas.left || current.right > canvas.right ||
      current.top < canvas.top || current.bottom > canvas.bottom) {
    dx += (canvas.left + canvas.right - current.left - current.right) / 2;
    dy += (canvas.top + canvas.bottom - current.top - current.bottom) / 2;
    transform();
  }
  return true;
}

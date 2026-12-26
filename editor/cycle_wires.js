// ED-008. The cycle worker returns one simple path per cyclic graph, hence
// at most one edge entering each target. Never infer a cycle from TYPE,
// an unresolved reference or a blocked consumer downstream.
const cycleWires = new WeakMap();
function clearCycleWires() {
  return cycleWires.delete(project);
}
function setCycleWires(paths) {
  const removed = clearCycleWires();
  if (!removed && !paths.length) return;
  const owner = project;
  if (paths.length) {
    const graphs = new Map();
    for (const d of defs()) {
      const key = libraryKey(d);
      graphs.set(key, graphs.has(key) ? null : d);
    }
    const marks = new WeakMap();
    for (const {graph, edges} of paths) {
      const body = graph === null ? owner : graphs.get(libraryKey(graph));
      if (!body) continue;
      const ids = new Map();
      for (const n of body.graph.nodes) ids.set(n.id, ids.has(n.id) ? null : n);
      // Reject the entire path if any slot cannot be matched exactly.
      if (!edges.length || !edges.every((edge, index) => {
        const target = ids.get(edge.target);
        const slots = edge.kind === "input" ? target?.inputs :
          edge.kind === "after" ? target?.after : null;
        return Number.isSafeInteger(edge.index) && edge.index >= 0 &&
          slots?.[edge.index] === edge.source && ids.get(edge.source) &&
          edge.target === edges[(index + 1) % edges.length].source;
      })) continue;
      for (const edge of edges) marks.set(ids.get(edge.target), {body, edge});
    }
    cycleWires.set(owner, marks);
  }
  // openCycles guards both the request and the document snapshot. Never
  // replace an active composition or alter selection, history or run state.
  if (!composing) {
    const viewport = () => $("nodes").querySelector(".loopDiagram, .branchStage");
    const view = expandedLoop && viewport();
    const scroll = view && [view.scrollLeft, view.scrollTop];
    draw();
    if (scroll) viewport()?.scrollTo(...scroll);
  }
}

function markCycleWire(element, body, target, source, index, kind) {
  const mark = cycleWires.get(project)?.get(target);
  if (!mark || mark.body !== body) return;
  const {edge} = mark;
  if (edge.kind !== kind || edge.index !== index ||
      edge.source !== source || edge.target !== target.id) return;
  const slot = (kind === "after" ? t("先行 ", "Run after ") : t("入力 ", "Input ")) + (index + 1);
  const label = t("循環経路", "Cycle path") + " · " + slot + " · " + source + " → " + target.id;
  element.classList.add("cycleWire");
  element.dataset.cycleKind = kind;
  element.dataset.cycleIndex = index;
  if (element.classList.contains("pin")) {
    element.setAttribute("aria-invalid", "true");
    element.title += "\n" + label;
    element.setAttribute("aria-label", element.title);
    return;
  }
  const title = element.querySelector("title");
  if (title) title.textContent += "\n" + label;
  else {
    const note = document.createElementNS(element.namespaceURI, "title");
    note.textContent = label;
    element.append(note);
  }
  return true;
}

function paintCycleWire(element, target, source, index, kind, position, destination) {
  if (!markCycleWire(element, current(), target, source, index, kind)) return;
  // These bends use full-size cards on the parent diagram only.
  if (kind === "after" && target.id === source) {
    // A vertical self-dependency would otherwise be hidden behind the card.
    const {x, y} = position, right = x + viewWidth(target), bottom = y + viewHeight(target);
    element.setAttribute("d", "M" + (x + 87) + " " + bottom +
      "v14H" + (right + 18) + "V" + (y - 14) + "H" + (x + 87) + "V" + y);
  }
  if (kind === "after" && target.id !== source) {
    const {x, y} = position, {x:u, y:v} = destination;
    // Leave and enter by the closest exposed faces on a backward run.
    if (x === u && y > v)
      element.setAttribute("d", "M" + (x + 87) + " " + y + "V" + (v + viewHeight(target)));
    else if (x > u) {
      const rail = Math.min(y, v) - 16;
      element.setAttribute("d", "M" + (x + 87) + " " + y + "V" + rail + "H" + (u + 87) + "V" + v);
    }
  }
}

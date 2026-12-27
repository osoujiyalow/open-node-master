// A visual diagnostic is valid only for the exact graph and both operands
// returned by the Rust validator. Never parse localized error strings.
let checkedWires;
function rememberWireIssue(owner, issue) {
  if (project !== owner || !["TYPE", "PROMOTION"].includes(issue?.code) ||
      issue.inputs?.length !== 2 || !Array.isArray(issue.invalid_indices)) return;
  const body = issue.graph === null ? owner : issue.graph && uniqueBranchTarget(issue.graph);
  if (!body) return;
  const byId = new Map();
  for (const n of body.graph.nodes) byId.set(n.id, byId.has(n.id) ? null : n);
  const target = byId.get(issue.target);
  if (!target || !["add", "subtract", "multiply", "divide"].includes(op(target)) ||
      target.inputs?.length !== 2 || !issue.inputs.every(({source, index}, i) =>
        index === i && target.inputs[i] === source && byId.get(source))) return;
  checkedWires = {owner, body, target, issue};
  if (!composing) drawKeepingRegionScroll();
}

function paintWireIssue(element, target, index, body = current()) {
  if (!checkedWires || checkedWires.owner !== project || checkedWires.body !== body ||
      checkedWires.target !== target) return;
  const {issue} = checkedWires;
  if (!issue.invalid_indices.includes(index) || issue.inputs[index]?.source !== target.inputs[index]) return;
  const reason = issue.code === "TYPE"
    ? t("数値を接続してください", "Connect a numeric value")
    : op(target) === "divide"
    ? t("両入力を精度を落とさず f64 に変換できる型にしてください",
        "Use input types that can both convert to f64 without precision loss")
    : t("両入力に共通の数値型がありません", "The inputs have no common numeric type");
  const types = issue.code === "PROMOTION"
    ? issue.inputs.map(input => declaredPinType(input.actual)).join(" / ") : "";
  const message = "[" + issue.code + "] " + reason + (types ? " (" + types + ")" : "") + " · " +
    t("入力 ", "Input ") + (index + 1) + " · " + issue.inputs[index].source + " → " + target.id;
  element.classList.add("wireIssue");
  element.dataset.wireIssue = issue.code;
  if (element.classList.contains("pin")) {
    element.setAttribute("aria-invalid", "true");
    element.title += "\n" + message;
    element.setAttribute("aria-label", element.title);
  } else {
    appendWireHint(element, message);
  }
}

// Typed inner wires already have a tooltip. Keep the type and the diagnostic.
function appendWireHint(element, message) {
  const title = element.querySelector("title");
  if (title) title.textContent += "\n" + message;
  else {
    const note = document.createElementNS(element.namespaceURI, "title");
    note.textContent = message;
    element.append(note);
  }
}

// A diagnostic can trigger a redraw before and after a worker response.
function drawKeepingRegionScroll() {
  const viewport = () => $("nodes").querySelector(".loopDiagram, .branchStage");
  const view = expandedLoop && viewport();
  const scroll = view && [view.scrollLeft, view.scrollTop];
  draw();
  if (scroll) viewport()?.scrollTo(...scroll);
}

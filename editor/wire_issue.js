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
  if (!target || !["add", "subtract", "multiply"].includes(op(target)) ||
      target.inputs?.length !== 2 || !issue.inputs.every(({source, index}, i) =>
        index === i && target.inputs[i] === source && byId.get(source))) return;
  checkedWires = {owner, body, target, issue};
  if (!composing) draw();
}

function paintWireIssue(element, target, index) {
  if (!checkedWires || checkedWires.owner !== project || checkedWires.body !== current() ||
      checkedWires.target !== target) return;
  const {issue} = checkedWires;
  if (!issue.invalid_indices.includes(index) || issue.inputs[index]?.source !== target.inputs[index]) return;
  const reason = issue.code === "TYPE"
    ? t("数値を接続してください", "Connect a numeric value")
    : t("両入力に共通の数値型がありません", "The inputs have no common numeric type");
  const message = "[" + issue.code + "] " + reason + " · " +
    t("入力 ", "Input ") + (index + 1) + " · " + issue.inputs[index].source + " → " + target.id;
  element.classList.add("wireIssue");
  element.dataset.wireIssue = issue.code;
  if (element.classList.contains("pin")) {
    element.setAttribute("aria-invalid", "true");
    element.title += "\n" + message;
    element.setAttribute("aria-label", element.title);
  } else {
    const title = document.createElementNS(element.namespaceURI, "title");
    title.textContent = message;
    element.append(title);
  }
}

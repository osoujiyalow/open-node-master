// Validate only the source's dependency cone. Other unfinished nodes should
// not prevent wiring two nodes together in a draft.
function innerWireSourceType(body, byId, source, child) {
  const visiting = new Set(), done = new Set();
  const invalid = () => Error(t("接続元の入力と型を確認してください。",
    "Check the source inputs and types."));
  function visit(n) {
    if (!n) throw invalid();
    if (n === child || visiting.has(n))
      throw Error(t("自己接続や循環する配線は作れません。",
        "Cannot connect a node to itself or create a cycle."));
    if (done.has(n)) return;
    visiting.add(n);
    for (const id of [...(n.inputs || []), ...(n.after || [])]) visit(byId.get(id));
    visiting.delete(n);
    done.add(n);
  }
  visit(source);

  // Order dependencies participate in cycle checks, not operand typing.
  const values = new Set([source]);
  for (const n of values)
    for (const id of n.inputs || []) values.add(byId.get(id));
  const types = new Map();
  const args = params(body);
  for (const n of done) {
    if (!values.has(n)) continue;
    const inputs = n.inputs || [];
    if (op(n) === "param") {
      const i = n.op.param.index;
      if (inputs.length || !Number.isInteger(i) || args[i] !== n ||
          args[i - 1]?.op.param.index === i || args[i + 1]?.op.param.index === i)
        throw invalid();
    } else if (op(n) === "constant") {
      const value = n.op.constant;
      if (inputs.length) throw invalid();
      if (value?.dtype === "f64" && typeof value.value === "string")
        numericLiteral("f64", value.value);
      else if (!Number.isFinite(value) && typeof value !== "boolean" &&
          typeof value !== "string" && !(Array.isArray(value) && value.every(Number.isFinite)))
        throw invalid();
    } else {
      const expected = loopTargetTypes(n);
      if (!expected || inputs.length !== expected.length ||
          expected.some((ty, i) => types.get(byId.get(inputs[i])) !== ty))
        throw invalid();
    }
    // In particular, greater can infer Bool even with missing inputs. Check
    // arity and operands above before consulting the shared result inference.
    const ty = typeOf(body, n.id, types);
    if (!["number", "bool", "text", "array"].includes(ty)) throw invalid();
  }
  return types.get(source);
}

function connectInnerWire(loop, body, source, child, index) {
  if (wire || composing || drag)
    throw Error(t("親画面の配線、文字入力、ドラッグを終了してください。",
      "Finish parent wiring, text composition and dragging first."));
  if (scope || !loop || !body || !source || !child || fixedLoopBody(loop) !== body)
    throw Error(t("メイン画面のループを開き直してください。",
      "Reopen the loop in the main diagram."));
  const list = body.graph.nodes;
  const byId = new Map(list.map(n => [n.id, n]));
  if (new Set(nodes().map(n => n.id)).size !== nodes().length || byId.size !== list.length ||
      !source.id || !child.id || byId.get(source.id) !== source || byId.get(child.id) !== child)
    throw Error(t("接続元と接続先の ID を確認し、選択し直してください。",
      "Check the source and target IDs and select both nodes again."));

  const links = list.reduce((sum, n) =>
    sum + (n.inputs?.length || 0) + (n.after?.length || 0), 0);
  const limit = () => Error(t("ノード数または配線数の上限を超えます。",
    "The node or wiring limit would be exceeded."));
  if (list.length > 1024 || links > 4096) throw limit();
  const ty = innerWireSourceType(body, byId, source, child);
  const inputs = loopTargetInputs(body, {child, index}, ty, source.id);
  if (links + inputs.length - (child.inputs?.length || 0) > 4096) throw limit();

  const next = list.map(n => n === child ? {...n, inputs} : n);
  const updated = {...body, graph:{...body.graph, nodes:next}};
  const candidate = {...project, subgraphs:defs().map(d => d === body ? updated : d)};
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  const diagram = measureLoopDiagram(next);
  change(() => {
    child.inputs = inputs;
    inlineSize = {w:Math.min(960, diagram.w + 168), h:Math.min(560, diagram.h + 74)};
  });
  fit();
}

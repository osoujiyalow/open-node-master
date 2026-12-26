// Rebind one body terminal without changing its callers, exports or data wires.
function planInnerTerminal(loop, body, source, role) {
  const region = isBranch(op(loop)) || loop.op.sequence;
  if (region && (role !== "output" ||
      (loop.op.sequence && sequenceViews.get(loop)?.step === "cleanup")))
    throw Error(t("分岐か通常の手順の出力を選択してください。",
      "Choose the output of a branch or a regular step."));
  const byId = checkInnerEndpoints(loop, body, source, source);
  if (role !== "output" && role !== "stop")
    throw Error(t("次回値か停止条件を選択してください。", "Choose Next or Stop."));
  if (role === "stop" && !usesLoopStop(loop))
    throw Error(t("先に For の早期終了を有効にしてください。",
      "Enable early exit on this For loop first."));
  if (body[role] === source.id) return null;

  // Inferred result type alone can accept an incomplete comparison.
  const nextType = innerWireSourceType(body, byId, source, null);
  if (region) {
    // A step can change its input type. Preserve its previous result type
    // so that the next step, and the other branch arms, remain compatible.
    if (!byId.has(body.output) || typeOf(body, body.output) !== nextType)
      throw Error(t("現在の出力と同じ型を接続してください。",
        "Connect a value of the same type as the current output."));
  } else checkLoopLink(body, role, source.id);
  const updated = {...body, [role]:source.id};
  const published = updated.exports ?? [];
  if (!byId.has(updated.output) || !Array.isArray(published) ||
      new Set(published).size !== published.length ||
      published.some(id => !byId.has(id) || id === updated.output))
    throw Error(t("主出力と追加出力は異なる有効なノードを指定してください。",
      "Choose distinct, existing nodes for the main output and exports."));

  if (region) return updated;

  // An implicit collector follows the main output. Named values and conditions
  // must still be exported by exactly the same IDs after the change.
  const seen = new Map();
  for (const n of nodes()) {
    if (n.inputs?.[0] !== loop.id) continue;
    if (n.op.collect) {
      if (collectBody(current(), n) !== body)
        throw Error(t("収集ノードの入力を確認してください。", "Check the collector input."));
      checkCollect(updated, n.op.collect, seen);
    }
    if (op(n) === "history" && (n.inputs.length !== 1 || !loop.op.for_loop ||
        typeOf(updated, updated.output, seen) !== "number"))
      throw Error(t("履歴には数値を返す For が必要です。",
        "History requires a For loop with a numeric output."));
  }
  return updated;
}

function connectInnerTerminal(loop, body, source, role) {
  const updated = planInnerTerminal(loop, body, source, role);
  if (!updated) return false;
  const candidate = {...project, subgraphs:defs().map(d => d === body ? updated : d)};
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  if (isBranch(op(loop)) || loop.op.sequence) {
    changeRegionBody(loop, body, body.graph.nodes, () => { body.output = source.id; });
    focusInnerTarget(loop, body, source);
  } else {
    change(() => { body[role] = source.id; });
  }
  return true;
}

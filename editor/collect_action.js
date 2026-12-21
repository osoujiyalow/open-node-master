// A collection may read the numeric or boolean primary result without an export.
// A condition must always be exported, even when it is also the stop signal.
function collectionChoices(n) {
  const result = {values:[], accepts:[], shared:false};
  if (scope || !n?.op?.for_loop || node(n.id) !== n) return result;
  const body = lookup(n.op.for_loop.body);
  if (!body || defs().filter(d => same(d, body)).length !== 1) return result;
  result.shared = loopBodyUses(body) !== 1;
  const children = new Map(body.graph.nodes.map(child => [child.id, child]));
  const published = new Set(body.exports || []);
  if (children.size !== body.graph.nodes.length || !children.has(body.output) ||
      published.has(body.output) || published.size !== (body.exports || []).length) return result;
  // Infer only after validating dependencies. Some operations have a fixed
  // result type even with missing or incompatible inputs in a saved draft.
  const seen = new Map(), checked = new Map();
  function candidateType(id) {
    if (checked.has(id)) return checked.get(id);
    checked.set(id, null); // also breaks cycles
    const child = children.get(id);
    if (!id || !child) return null;
    const k = op(child), inputs = child.inputs || [];
    if (inputs.some(src => !candidateType(src))) return null;
    if (k === "call") {
      const callee = lookup(child.op.call), args = params(callee);
      if (!callee || inputs.length > args.length ||
          args.slice(inputs.length).some(p => !Object.hasOwn(p.op.param, "default"))) return null;
    } else if (k === "param") {
      if (inputs.length) return null;
    } else if (k !== "array" && !hasListPins(k) && !(k === "log" && inputs.length === 1) &&
               count(child) !== inputs.length) return null;

    const types = inputs.map(src => checked.get(src));
    // Loop wrapping supports a narrower set of operands. Preserve typed
    // numeric expressions here, validating their common type before use.
    if (types.some(ty => ty.scalar) && (comparisonOps.has(k) ||
        ["add", "subtract", "multiply", "divide", "clamp", "in_range"].includes(k))) {
      if (types.length !== (k === "clamp" || k === "in_range" ? 3 : 2)) return null;
      if (k === "divide") promotedType(...types, "number");
      else promotedType(...types);
    } else if (types.some(ty => ty.scalar) && ["negate", "absolute", "select"].includes(k)) {
      // inferType validates the signed operand or boolean and numeric branches.
      if (types.length !== (k === "select" ? 3 : 1)) return null;
    } else if (["size", "sum", "index", "append"].includes(k) && types[0]?.vector) {
      if (types.length !== (["size", "sum"].includes(k) ? 1 : 2) ||
          (k === "index" && types[1] !== "number") ||
          (k === "append" && scalarKind(types[1]) !== types[0].vector)) return null;
    } else if (realFunctions.has(k) || comparisonOps.has(k) || booleanOps.has(k) ||
        ["constant", "negate", "absolute", "reciprocal", "add", "subtract",
          "multiply", "divide", "in_range", "clamp", "select", "array", "index",
          "append", "size", "sum", "concat", "length", "byte_length", "case",
          "array_trip_count"].includes(k)) {
      checkWrapOperation(child, src => checked.get(src));
    }
    const ty = typeOf(body, id, seen);
    checked.set(id, ty);
    return ty;
  }
  // Prefer the primary output and preserve the order of existing exports.
  const ids = new Set([body.output, ...published]);
  if (!result.shared) for (const id of children.keys()) ids.add(id);
  for (const id of ids) {
    try {
      const ty = candidateType(id);
      if (collectedType(ty)) result.values.push(id);
      if (ty === "bool" && id !== body.output) result.accepts.push(id);
    } catch { /* Skip a draft node whose type is unresolved. */ }
  }
  return result;
}

function showCollection(n, valueId, acceptId) {
  if (composing || drag)
    throw Error(t("文字入力とドラッグを終了してください。", "Finish text composition and dragging first."));
  const choices = collectionChoices(n);
  if (!choices.values.includes(valueId) || !choices.accepts.includes(acceptId))
    throw Error(choices.shared
      ? t("共有本体では公開済みの出力だけを選択できます。",
          "Only published outputs are available for a shared body.")
      : t("メインの For ループから収集する値と真偽値の条件を選択してください。",
          "Choose a value and a Boolean condition from a For loop in the main graph."));

  const list = nodes(), body = lookup(n.op.for_loop.body);
  if (new Set(list.map(item => item.id)).size !== list.length)
    throw Error(t("ノード ID の重複を解消してください。", "Resolve duplicate node IDs first."));
  const config = {accept:acceptId};
  if (valueId !== body.output) config.value = valueId;
  const publish = [...new Set([config.value, acceptId])].filter(id => id && !body.exports?.includes(id));
  const updated = publish.length ? {...body, exports:[...(body.exports || []), ...publish]} : body;
  checkCollect(updated, config);

  // Match the full tuple. An unresolved empty string is not the primary port.
  const matches = list.filter(item => item.inputs?.length === 1 && item.inputs[0] === n.id &&
    item.op.collect?.accept === acceptId && (item.op.collect.value ?? undefined) === config.value);
  const matchIds = new Set(matches.map(item => item.id));
  const existing = list.find(item => op(item) === "display" && item.inputs?.length === 1 &&
    matchIds.has(item.inputs[0]));
  if (existing && !publish.length) {
    selected = new Set([existing.id]);
    wire = null;
    draw();
    inspect();
    renderTree();
    fit();
    return existing.id;
  }

  const fresh = loopHistoryIds();
  const collect = matches[0] || {id:fresh.collect, op:{collect:config}, inputs:[n.id]};
  const display = existing || {id:fresh.display, label:"条件付き収集 / Accepted values",
    op:"display", inputs:[collect.id]};
  const added = existing ? [] : matches.length ? [display] : [collect, display];
  const links = list.reduce((sum, item) =>
    sum + (item.inputs?.length || 0) + (item.after?.length || 0), 0);
  if (list.length + added.length > 1024 || links + added.length > 4096)
    throw Error(t("ノード数または配線数の上限を超えます。", "The node or wiring limit would be exceeded."));
  const layout = added.length
    ? {...project.layout, onm3:loopHistoryLayout(matches[0] || n, added)}
    : project.layout;
  const candidate = {
    ...project,
    graph:{...project.graph, nodes:[...list, ...added]},
    subgraphs:defs().map(d => d === body ? updated : d),
    layout,
  };
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  change(() => {
    if (publish.length) body.exports = updated.exports;
    list.push(...added);
    project.layout = layout;
    selected = new Set([display.id]);
  });
  if (node(display.id) !== display || lookup(n.op.for_loop.body) !== body)
    throw Error(t("収集結果を表示できませんでした。", "Could not show the collection."));
  fit();
  return display.id;
}

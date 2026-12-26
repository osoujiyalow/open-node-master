// ED-004–007. Classify the producer's value, not the operation's palette
// category, a consumer's expected type, or data from a previous execution.
function diagramWireTypes(graph) {
  const seen = new Map(), indexes = new Map(), labels = new Map();
  // typeOf recursively looks up inputs, sometimes in another definition.
  // Index each visited graph once and reject ambiguous IDs on every lookup.
  seen.resolveNode = (owner, id) => {
    if (!owner || typeof id !== "string" || !id.trim()) return;
    if (!indexes.has(owner)) {
      if (owner !== graph && uniqueBranchTarget(ref(owner)) !== owner) return;
      const index = new Map();
      for (const n of owner.graph.nodes)
        index.set(n.id, index.has(n.id) ? null : n);
      indexes.set(owner, index);
    }
    const node = indexes.get(owner).get(id);
    if (!node || !items.has(op(node))) return;
    // inferType's legacy fallback for an unsupported literal is numeric.
    // A malformed draft must not acquire a numeric wire by default.
    if (op(node) === "constant") {
      const value = node.op.constant;
      if (!Number.isFinite(value) && typeof value !== "string" && typeof value !== "boolean" &&
          !Array.isArray(value) && !numericKinds.includes(value?.dtype)) return;
    }
    return node;
  };

  const unknown = {kind:"unknown", label:t("型不明", "Unknown type")};
  const number = t("数値", "Number"), bool = t("真偽値", "Boolean");
  // Known specialist types share neutral styling but keep their own label.
  const neutral = new Map([
    ["enum", t("列挙", "Enum")], ["index_option", t("検索位置（任意）", "Optional index")],
    ["bytes", t("バイト列", "Bytes")], ["path", t("パス", "Path")],
    ["timestamp", t("タイムスタンプ", "Timestamp")], ["rng_state", t("乱数状態", "RNG state")],
    ["bit_set", t("ビット集合", "Bit set")], ["set", t("集合", "Set")],
    ["bool_set", t("真偽値集合", "Boolean set")], ["fixed", t("固定小数点", "Fixed point")],
    ["complex", t("複素数", "Complex")],
  ]);
  function classify(type) {
    if (type === "bool") return {kind:"bool", label:bool};
    if (type === "text") return {kind:"text", label:t("文字列", "Text")};
    if (type?.bool_tensor?.rank > 0)
      return {kind:"bool", array:true, label:t("真偽値配列", "Boolean array")};
    const dtype = type === "array" || type === "number" ? "f64" :
      type?.scalar ?? type?.vector ?? type?.tensor?.dtype;
    if (!numericKinds.includes(dtype)) {
      const name = neutral.get(typeof type === "string" ? type : Object.keys(type ?? {})[0]);
      return name ? {kind:"unknown", label:name} : unknown;
    }
    const array = type === "array" || !!type.vector || !!type.tensor;
    const name = array ? t("数値配列", "Numeric array") : number;
    return {kind:"number", array, label:name + " (" + dtype + ")"};
  }
  function source(id) {
    if (!id) return unknown;
    if (!labels.has(id)) {
      let info = unknown;
      try {
        info = classify(typeOf(graph, id, seen));
      } catch {
        // Incomplete, cyclic and ill-typed drafts must still be editable.
      }
      labels.set(id, info);
    }
    return labels.get(id);
  }

  // lines() also runs on pointer moves. Reuse this draw's classifications
  // until the next draw, including while changing a route or dragging a node.
  return (element, id, output) => {
    const info = source(id);
    element.dataset.wireKind = info.kind;
    if (info.array) element.dataset.wireArray = "true";
    if (output === undefined) return info;
    const name = output ? id : t("入力", "Input");
    const type = !output && !id ? t("未接続", "Unconnected") : info.label;
    element.title += " · " + name + " · " + type;
    element.setAttribute("aria-label", element.title);
  };
}

// UI-012. Build the entire forest before applying expansion state so a
// collapsed branch cannot hide a broken parent link or duplicate identity.
function visibleTreeRows(items, expanded) {
  if (!Array.isArray(items) || !(expanded instanceof Set))
    throw Error(t("ツリー項目と展開するIDの集合を確認してください。",
      "Check the tree items and set of expanded IDs."));
  const children = new Map([[null, []]]);
  for (const item of items) {
    if (typeof item?.id !== "string" || !item.id.trim())
      throw Error(t("ツリー項目のIDが空または不正です。", "Invalid or empty tree item ID."));
    if (children.has(item.id))
      throw Error(t("ツリー項目のIDが重複しています。", "Duplicate tree item ID.") + " · " + item.id);
    children.set(item.id, []);
  }
  for (const {id, parent} of items) {
    if (!children.has(parent))
      throw Error(t("親項目が見つかりません。", "Missing parent item.") + " · " + id);
    children.get(parent).push(id);
  }

  // Each item has exactly one parent. A cycle cannot be reached from any
  // root, so counting all visited items also detects disconnected cycles.
  const visible = [];
  const stack = [{id:null, show:true}];
  let visited = 0;
  while (stack.length) {
    const {id, show} = stack.pop();
    if (id !== null) {
      visited++;
      if (show) visible.push(id);
    }
    const showChildren = show && (id === null || expanded.has(id));
    const list = children.get(id);
    for (let i = list.length - 1; i >= 0; i--)
      stack.push({id:list[i], show:showChildren});
  }
  if (visited !== items.length)
    throw Error(t("親項目の参照が循環しています。", "Cycle in tree parent links."));
  return visible;
}

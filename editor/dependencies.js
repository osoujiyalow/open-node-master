// Rows double as a FIFO queue. A row's index addresses the editor scope,
// while its parents point into this list, including any back edges.
function dependencyView(p, scopeIndex) {
  const definitions = p.subgraphs ?? [];
  if (!Number.isInteger(scopeIndex) || scopeIndex < 0 || scopeIndex > definitions.length) return [];
  const scopes = new Map(), seen = new Map();
  definitions.forEach((definition, i) => {
    const key = libraryKey(definition);
    // Never offer an arbitrary target for an ambiguous reference in a draft.
    scopes.set(key, scopes.has(key) ? -1 : i + 1);
  });
  const root = scopeIndex ? definitions[scopeIndex - 1] : {id:"", version:0};
  const rows = [{id:root.id, version:root.version, index:scopeIndex, depth:0, parents:[]}];
  if (scopeIndex) seen.set(libraryKey(root), 0);
  for (let parent = 0; parent < rows.length; parent++) {
    const {index, depth} = rows[parent];
    if (index < 0) continue;
    const owner = index ? definitions[index - 1] : p;
    for (const {op} of owner.graph.nodes) {
      for (const target of graphTargets(op)) {
        const key = libraryKey(target);
        let row = seen.get(key);
        if (row === undefined) {
          row = rows.length;
          seen.set(key, row);
          rows.push({id:target.id, version:target.version, index:scopes.get(key) ?? -1,
            depth:depth + 1, parents:[]});
        }
        // Each parent is visited once, so all its repeated edges are adjacent
        // in the target's parent list, even across several calling nodes.
        const parents = rows[row].parents;
        if (parents.at(-1) !== parent) parents.push(parent);
      }
    }
  }
  return rows;
}

function openDependencies() {
  if (composing || $("dependencyDialog")) return;
  const source = project, rows = dependencyView(source, scope);
  const dialog = el(document.body, "dialog");
  dialog.id = "dependencyDialog";
  dialog.setAttribute("aria-labelledby", "dependencyTitle");
  const bar = el(dialog, "div", undefined, "dependencyBar");
  el(bar, "h2", t("依存関係", "Dependencies")).id = "dependencyTitle";
  button(bar, t("閉じる", "Close"), () => dialog.close());
  let cancelRepair;
  dialog.onclose = () => { cancelRepair?.(); dialog.remove(); };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  const label = row => row.index === 0 ? t("メイン", "Main") : row.id + " @" + row.version;
  const count = depth => rows.filter(r => Math.min(r.depth, 2) === depth).length;
  el(dialog, "p", t("直接", "Direct") + " " + count(1) + "  ·  " +
    t("間接", "Transitive") + " " + count(2) + "  ·  " +
    t("未解決", "Unresolved") + " " + rows.filter(r => r.index < 0).length);
  const list = el(dialog, "ol");
  list.id = "dependencyRows";
  const pager = el(dialog, "div", undefined, "dependencyBar");
  let start = 0;
  const size = 50;
  const prev = button(pager, t("前へ", "Previous"), () => {start -= size; renderPage(prev);});
  const position = el(pager, "span");
  position.setAttribute("aria-live", "polite");
  const next = button(pager, t("次へ", "Next"), () => {start += size; renderPage(next);});
  if (rows.length <= size) pager.remove();
  function renderPage(trigger) {
    list.replaceChildren();
    list.start = start + 1;
    for (const row of rows.slice(start, start + size)) {
      const item = el(list, "li");
      item.dataset.depth = row.depth;
      item.dataset.index = row.index;
      const line = el(item, "div", undefined, "dependencyLine");
      el(line, "b", row.depth === 0 ? t("起点", "Root") :
        row.depth === 1 ? t("直接", "Direct") : t("間接", "Transitive") + " · " + row.depth);
      if (row.index < 0) {
        el(line, "span", label(row) + " · " + t("未解決", "Unresolved"), "error");
        button(line, t("修復", "Repair"), () => {
          if (composing || source !== project || !dialog.open) return;
          cancelRepair?.();
          cancelRepair = showRepair(dialog,source,row);
        }, "repairOpen");
      } else {
        button(line, label(row), () => {
          dialog.close();
          const target = defs()[row.index - 1];
          if (project === source && scope !== row.index &&
              (!row.index || (target && same(target, row)))) treeOpen(row.index);
        });
      }
      if (row.parents.length) {
        // Use row numbers to avoid multiplying long user IDs on dense graphs.
        el(item, "small", t("参照元 ", "Referenced by ") +
          row.parents.map(i => "#" + (i + 1)).join(", "));
      }
    }
    list.scrollTop = 0;
    prev.disabled = start === 0;
    position.textContent = (start + 1) + "–" + Math.min(start + size, rows.length) + " / " + rows.length;
    next.disabled = start + size >= rows.length;
    if (trigger?.disabled) (trigger === next ? prev : next).focus();
  }
  renderPage();
  dialog.showModal();
}

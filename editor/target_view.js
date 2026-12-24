// Inspect the graph captured at dialog open. A change of preview target
// neither configures a device nor changes the Run command.
function openTargetPlan() {
  if (composing || document.querySelector("dialog[open]")) return;
  const dialog = el(document.body,"dialog");
  dialog.id = "targetDialog";
  dialog.setAttribute("aria-labelledby","planTitle");
  const header = el(dialog,"div",undefined,"planHeader");
  el(header,"h2",t("対象環境と実行計画","Target and execution plan")).id = "planTitle";
  el(dialog, "strong", name);
  button(header,t("閉じる","Close"),() => { if (!composing) dialog.close(); });
  el(dialog,"p",t("対象を切り替えて対応状況と処理順を確認します。グラフは実行せず、収録や機器の起動も行いません。",
    "Switch targets to check compatibility and execution order. No nodes run and no acquisition or device starts."));
  const target = el(el(dialog,"label",t("対象環境","Target")),"select");
  target.id = "planTarget";
  target.add(new Option(t("計算のみ","Compute only"),"compute"));
  target.add(new Option(t("模擬収録あり","Mock acquisition"),"mock"));
  const status = el(dialog,"p");
  status.id = "planStatus";
  status.setAttribute("role","status");
  const error = el(dialog,"div");
  error.id = "planError";
  error.setAttribute("role","alert");
  const unsupported = el(dialog,"div");
  unsupported.id = "planUnsupported";
  const graphs = el(dialog,"div");
  graphs.id = "planGraphs";
  const input = new TextEncoder().encode(str(project)).buffer;
  let request;
  async function update() {
    request?.abort();
    const current = request = new AbortController();
    const selected = target.value;
    const stale = () => !dialog.open || request !== current || selected !== target.value;
    status.textContent = t("検証中…","Checking…");
    error.textContent = "";
    unsupported.replaceChildren();
    graphs.replaceChildren();
    try {
      const plan = await requestDocument(input, {planTarget:selected}, current.signal);
      if (stale()) return;
      if (plan.target !== selected) throw Error(t("対象環境が一致しません。","Mismatched target."));
      const count = plan.unsupported.length;
      status.textContent = count
        ? t("未対応のノード数 ", "Unsupported nodes · ") + count
        : t("対応しています。グラフ数 ", "Compatible · Graphs ") + plan.graphs.length;
      showTargetRows(plan,unsupported,graphs);
    } catch (e) {
      if (stale()) return;
      status.textContent = "";
      error.textContent = e.message;
    }
  }
  target.onchange = update;
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { request?.abort(); dialog.remove(); };
  dialog.showModal();
  update();
}
// The planner returns either incompatibilities or schedules, never both.
function showTargetRows(plan, unsupported, graphs) {
  unsupported.replaceChildren();
  graphs.replaceChildren();
  const blocked = plan.unsupported.length > 0;
  const parent = blocked ? unsupported : graphs;
  const scopeName = scope => scope ? scope.id + "@" + scope.version : t("メイン", "Main");
  const rows = blocked ? plan.unsupported : [];
  if (!blocked) {
    for (const {scope, levels} of plan.graphs) {
      const start = rows.length;
      levels.forEach((ids, i) => {
        for (const id of ids) rows.push({scope, id, level: i + 1});
      });
      if (rows.length === start) rows.push({scope});
    }
    if (!rows.length) {
      el(parent, "p", t("グラフなし", "No graphs"));
      return;
    }
  }

  const size = 100;
  let offset = 0;
  const pager = el(parent, "div", undefined, "planPager");
  pager.hidden = rows.length <= size;
  const previous = button(pager, t("前のページ", "Previous page"), () => move(-size));
  const status = el(pager, "span");
  status.setAttribute("aria-live", "polite");
  const next = button(pager, t("次のページ", "Next page"), () => move(size));
  previous.type = next.type = "button";
  const list = el(parent, "div", undefined, "planRows");

  function move(delta) {
    offset += delta;
    draw();
    if (next.disabled) previous.focus();
    else if (previous.disabled) next.focus();
  }
  function draw() {
    const end = Math.min(offset + size, rows.length);
    previous.disabled = offset === 0;
    next.disabled = end === rows.length;
    status.textContent = t("項目 ", "Items ") + (offset + 1) + "–" + end + " / " + rows.length;
    list.replaceChildren();
    for (let i = offset; i < end; i++) {
      const {scope, id, level, operation} = rows[i];
      const name = scopeName(scope);
      if (id === undefined) {
        el(list, "div", name + t(" · 空のグラフ", " · Empty graph"), "emptyGraph");
        continue;
      }
      const detail = blocked ? t("非対応 · ", "Unsupported · ") + operation :
        t("レベル ", "Level ") + level;
      const row = el(list, "div", name + " · " + detail + " · " + id,
        blocked ? "unsupportedNode" : "planNode");
      row.dataset.node = id;
      if (!blocked) row.dataset.level = level;
    }
    list.scrollTop = 0;
  }
  draw();
}

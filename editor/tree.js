"use strict";

// Keep navigation state out of .onm data and the graph's undo history.
let treeProject,
  treeCollapsed = false,
  treeQuery = "";
const treeExpanded = new Set();

function treeOpen(index, target) {
  if (composing) return;
  resetFrames();
  go(index);
  if (!target) return;
  selected = new Set([target.id]);
  const canvas = $("canvas"),
    point = positions().get(target.id);
  // A full-graph fit may make an individual node too small to inspect.
  scale = Math.max(0.85, scale);
  dx = canvas.clientWidth / 2 - scale * (point.x + 87);
  dy =
    20 +
    Math.max(0, (canvas.clientHeight - 78 - height(target) * scale) / 2) -
    scale * point.y;
  transform();
  draw();
  inspect();
  renderTree();
}

function treeRenameProject() {
  if (composing) return;
  const input = prompt(t("プロジェクト名", "Project name"), name);
  if (input === null) return;
  const next = input
    .trim()
    .replace(/\.onm$/i, "")
    .trim();
  if (!next || /[\\/:*?"<>|\x00-\x1f]|\.$/.test(next))
    return fail(
      t("有効なファイル名を入力してください。", "Enter a valid file name."),
    );
  if (next !== name)
    change(() => {
      name = next;
    });
}

function renderTree() {
  const tree = $("projectTree");
  if (treeProject !== project) {
    treeProject = project;
    treeExpanded.clear();
    treeExpanded.add('subgraphs');
    treeQuery = "";
  }
  const recoveryOpen = $("treeRecovery")?.hidden === false;
  const previousScroll = $("treeList")?.scrollTop || 0;
  tree.replaceChildren();
  const top = el(tree, "div", undefined, "tree-line");
  const toggle = button(
    top,
    (treeCollapsed ? "▸ " : "▾ ") + t("プロジェクト", "Project"),
    () => {
      treeCollapsed = !treeCollapsed;
      renderTree();
      $("treeToggle").focus();
    },
  );
  toggle.id = "treeToggle";
  toggle.setAttribute("aria-expanded", String(!treeCollapsed));
  const recovery = el(tree, "div");
  recovery.id = "treeRecovery";
  recovery.hidden = !recoveryOpen;
  const history = button(top, "↶ ", () => {
    recovery.hidden = !recovery.hidden;
    history.setAttribute("aria-expanded", String(!recovery.hidden));
  });
  history.id = "treeRecoveryToggle";
  history.title = t("自動保存と復元", "Autosave & recovery");
  history.setAttribute("aria-label", history.title);
  history.setAttribute("aria-controls", recovery.id);
  history.setAttribute("aria-expanded", String(recoveryOpen));
  el(history, "span").id = "recoveryCount";
  renderRecovery(recovery);
  if (treeCollapsed) return;
  const tools = el(tree, "div", undefined, "tree-line");
  const rename = button(tools, name, treeRenameProject);
  rename.id = "treeRename";
  rename.title = t("名前を変更", "Rename") + " · " + name;
  const actions = el(tree, "div", undefined, "tree-line");
  const compare = button(actions, t("旧版と比較", "Compare"), openComparison);
  compare.id = "compare";
  compare.setAttribute("aria-haspopup", "dialog");
  const dependencies = button(actions, t("依存関係", "Dependencies"), openDependencies);
  dependencies.id = "dependencies";
  dependencies.setAttribute("aria-haspopup", "dialog");
  const replace = button(el(tree, "div", undefined, "tree-line"), t("表示名・注釈の置換", "Replace labels and notes"), openLabelReplacement);
  replace.id = "replaceLabels";
  replace.setAttribute("aria-haspopup", "dialog");
  replace.parentNode.classList.add("treeTools");
  const plan = button(replace.parentNode, t("実行計画", "Plan"), openTargetPlan);
  plan.id = "targetPlan";
  const traceButton = button(replace.parentNode,t("周期ログ","Timing CSV"),openRegionTrace);
  traceButton.id = "traceOpen";
  traceButton.setAttribute("aria-haspopup","dialog");
  const recursive = button(replace.parentNode,t("再帰を試す","Try recursion"),openRecursive);
  recursive.id = "recursiveOpen";
  const cycles = button(replace.parentNode, t("循環経路", "Cycle paths"), openCycles);
  cycles.id = "cyclesOpen";
  const transfers = button(replace.parentNode, t("配線再生", "Replay wires"), openTransfers);
  transfers.id = "transfersOpen";
  const settings = button(replace.parentNode, t("デバッグ設定", "Debug settings"), openDebugSettings);
  settings.id = "debugSettingsOpen";
  const regression = button(replace.parentNode, t("回帰比較", "Regression"), openRegression);
  regression.id = "regressionOpen";
  const reports = button(replace.parentNode, t("実行別レポート", "Run reports"), openReportView);
  reports.id = "reportOpen";
  reports.setAttribute("aria-haspopup", "dialog");
  regression.setAttribute("aria-haspopup", "dialog");
  settings.setAttribute("aria-haspopup", "dialog");
  transfers.setAttribute("aria-haspopup", "dialog");
  cycles.setAttribute("aria-haspopup", "dialog");
  recursive.setAttribute("aria-haspopup","dialog");
  plan.setAttribute("aria-haspopup","dialog");
  const importer = button(tools, "＋", () => $("libraryFile").click());
  importer.id = "treeImport";
  importer.title = t("ライブラリを読み込む", "Import library");
  importer.setAttribute("aria-label", importer.title);
  const search = el(tree, "input");
  search.type = "search";
  search.id = "treeSearch";
  search.placeholder = t("グラフ・ノード検索", "Find graph or node");
  search.setAttribute("aria-label", search.placeholder);
  search.value = treeQuery;
  const list = el(tree, "div");
  list.id = "treeList";

  function showRows() {
    list.replaceChildren();
    const query = treeQuery.trim().toLowerCase();
    const rows = [], graphs = new Map();
    const expandedIds = new Set();
    let count = 0;
    for (const [index, graph] of [project, ...defs()].entries()) {
      const text = index
        ? graph.id + " @" + graph.version
        : t("メイン", "Main");
      const key = index ? str(ref(graph)) : "main";
      const graphMatch = (index ? text : "メイン Main")
        .toLowerCase()
        .includes(query);
      const matches = graphMatch
        ? graph.graph.nodes
        : graph.graph.nodes.filter((n) =>
            [n.id, n.label, op(n), items.get(op(n))?.line].some((value) =>
              value?.toLowerCase().includes(query),
            ),
          );
      if (!graphMatch && !matches.length) continue;
      if (index) count++;
      if (index && count === 1) {
        rows.push({id:"subgraphs", parent:null});
        if (query || treeExpanded.has("subgraphs")) expandedIds.add("subgraphs");
      }
      // Row identity is local to this render. Keep expansion by stable graph
      // reference even if a subgraph moves in the definition list.
      const id = "graph-" + index;
      rows.push({id, parent:index ? "subgraphs" : null});
      graphs.set(id, {index, graph, text, key, matches});
      if (query || treeExpanded.has(key)) {
        expandedIds.add(id);
        rows.push({id:id + "-nodes", parent:id});
      }
    }
    const visible = new Set(visibleTreeRows(rows, expandedIds));
    for (const id of visible) {
      if (id === "subgraphs") {
        const open = expandedIds.has(id);
        const group = button(list, (open ? "▾ " : "▸ ") + t("サブグラフ", "Subgraphs") + " · " + count, () => {
          if (composing || !group.isConnected) return;
          const scroll = list.scrollTop;
          if (open) treeExpanded.delete(id);
          else treeExpanded.add(id);
          showRows();
          list.scrollTop = scroll;
          $("treeGroup")?.focus();
        });
        group.id = "treeGroup";
        group.disabled = !!query;
        group.setAttribute("aria-expanded", String(open));
        continue;
      }
      if (!graphs.has(id)) continue;
      const {index, graph, text, key, matches} = graphs.get(id);
      const branch = el(list, "div");
      branch.dataset.treeScope = index;
      const row = el(branch, "div", undefined, "tree-line");
      const expanded = visible.has(id + "-nodes");
      const arrow = button(
        row,
        expanded ? "▾" : "▸",
        () => {
          const scroll = list.scrollTop;
          if (expanded) treeExpanded.delete(key);
          else treeExpanded.add(key);
          showRows();
          list.scrollTop = scroll;
          list
            .querySelector('[data-tree-scope="' + index + '"] .tree-expand')
            ?.focus();
        },
        "tree-expand",
      );
      arrow.setAttribute("aria-expanded", String(expanded));
      arrow.setAttribute("aria-label", t("ノード一覧", "Nodes") + " · " + text);
      arrow.disabled = !!query || !matches.length;
      const open = button(row, text, () => treeOpen(index), "tree-open");
      open.title =
        text + " · " + graph.graph.nodes.length + t(" ノード", " nodes");
      if (index === scope) open.setAttribute("aria-current", "true");
      if (index) {
        const call = button(
          row,
          "＋",
          () => add("call", undefined, undefined, graph),
          "tree-call",
        );
        call.disabled = index === scope || !!$("caseFrame");
        call.title = t("呼出ノードを追加", "Add call") + " · " + text;
        call.setAttribute("aria-label", call.title);
        const save = button(
          row,
          "⇩",
          () => exportLibrary(graph),
          "tree-export",
        );
        save.title = t("ライブラリを書き出す", "Export library") + " · " + text;
        save.setAttribute("aria-label", save.title);
      }
      if (!expanded) continue;
      for (const n of matches) {
        const labels = n.label?.split(" / ");
        const caption = labels?.length === 2 ? t(...labels) : n.label || n.id;
        const child = button(
          branch,
          caption,
          () => treeOpen(index, n),
          "tree-node",
        );
        child.dataset.treeNode = n.id;
        child.title =
          n.id + " · " + title(op(n)) + (n.label ? " · " + n.label : "");
        child.style.setProperty("--tree-color", items.get(op(n)).color);
        if (index === scope && selected.has(n.id))
          child.setAttribute("aria-current", "true");
      }
    }
    if (!list.children.length) el(list, "small", t("一致なし", "No matches"));
  }
  function filterTree() {
    if (!search.isConnected || activeCompositions.has(search) || search.value === treeQuery) return;
    treeQuery = search.value;
    showRows();
    list.scrollTop = 0;
  }
  search.oninput = e => { if (!e.isComposing) filterTree(); };
  search.addEventListener("compositionend", () => queueMicrotask(filterTree));
  showRows();
  list.scrollTop = previousScroll;
}

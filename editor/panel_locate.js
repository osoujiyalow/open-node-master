// Panel controls always belong to Main, even if the user opened the panel
// while viewing a subgraph. Match the node object as well as its saved ID.
function livePanelTerminal(owner, target, id, kind) {
  if (project !== owner || !id?.trim() || target.id !== id || op(target) !== kind ||
      composing || job || dbg.worker || wire || drag || $("caseFrame") ||
      document.querySelector("dialog[open]")) return false;
  const matches = owner.graph.nodes.filter(n => n.id === id);
  return matches.length === 1 && matches[0] === target;
}

function panelLocator() {
  const owner = project;
  const counts = new Map();
  for (const n of owner.graph.nodes) counts.set(n.id, (counts.get(n.id) || 0) + 1);
  return (container, target) => {
    const id = target.id, kind = op(target);
    if (!id?.trim() || counts.get(id) !== 1) return;
    const locate = button(container, t("↗ 端子", "↗ Terminal"), event => {
      if (event.defaultPrevented || !locate.isConnected || $("dashboard").hidden ||
          !livePanelTerminal(owner, target, id, kind)) return;
      // Both layouts validate every draft. Keep the panes visible when
      // paired and reveal a rejected field before changing graph scope.
      if (splitView()) {
        if (!commitPanel()) return;
      } else {
        showDashboard(false);
        if (!$("dashboard").hidden) return;
      }
      if (!diagramActive() || !livePanelTerminal(owner, target, id, kind)) return;
      treeOpen(0, target);
      const card = $("nodes").querySelector(".node.selected");
      if (card?.dataset.id === id) {
        card.tabIndex = -1;
        card.focus({preventScroll:true});
        if (splitView()) $("canvas").scrollIntoView({block:"nearest"});
      }
    }, "panelLocate");
    locate.type = "button";
    locate.disabled = !!job || !!dbg.worker || !!wire;
    locate.title = t("入力を適用して配線図の端子へ移動", "Apply inputs and locate terminal on diagram") + " · " + id;
    locate.setAttribute("aria-label", locate.title);
  };
}

function addDiagramLocate(action, target) {
  const owner = project, id = target.id, kind = op(target);
  const output = kind === "display";
  if (scope || (!output && !["constant", "enum_select", "bool_tensor", "rng_state"].includes(kind)) ||
      !livePanelTerminal(owner, target, id, kind)) return;
  action("locate-panel", t("操作パネルで表示", "Show on front panel"), () => {
    if (scope || !diagramActive() || selected.size !== 1 || !selected.has(id) ||
        !livePanelTerminal(owner, target, id, kind)) return;
    if (!splitView()) showDashboard(true);
    const root = $("dashboard");
    if (root.hidden) return;
    const page = output ? "outputs" : "inputs";
    root.querySelector('.panelTabs [data-page="' + page + '"]')?.click();
    const field = output
      ? [...root.querySelectorAll(".dash-card")].find(card => card.dataset.output === id)
      : dashboardFields.find(entry => entry.node === target)?.field;
    if (!field) return;
    if (output) field.tabIndex = -1;
    field.focus({preventScroll:true});
    field.scrollIntoView({block:"nearest"});
  });
}

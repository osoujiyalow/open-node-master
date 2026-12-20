// Graph-qualified keys keep equal local IDs in different definitions independent.
function paintDebug() {
  const graph = debugGraph();
  const at =
    dbg.open && (dbg.state === "paused" || dbg.state === "running") && dbg.at;
  const currentKey = at && debugKey(at.graph, at.id);
  for (const card of $("nodes").children) {
    const key = debugKey(graph, card.dataset.id);
    const breakpoint = dbg.breaks.has(key);
    const probe = dbg.probes.has(key);
    const here = key === currentKey;
    const entry = dbg.open && dbg.values.get(key);
    card.classList.toggle("hasBreakpoint", breakpoint);
    card.classList.toggle("hasProbe", probe);
    card.classList.toggle("debugCurrent", here);
    card.classList.toggle("debugExecuted", !!entry);

    let badges = card.querySelector(".debugBadges");
    if (here || breakpoint || probe) {
      badges ??= el(card, "div", undefined, "debugBadges");
      const badge = (kind, visible, label) => {
        const existing = badges.querySelector("." + kind);
        if (!visible) return existing?.remove();
        const mark = existing || el(badges, "span", undefined, kind);
        mark.setAttribute("role", "img");
        mark.setAttribute("aria-label", label);
        mark.title = label;
      };
      badge("breakBadge", breakpoint, t("ブレークポイント", "Breakpoint"));
      badge("probeBadge", probe, t("プローブ", "Probe"));
      badge("currentBadge", here, t("現在のノード", "Current node"));
    } else badges?.remove();

    // Preserve the normal value/signature underneath, including Display output.
    let preview = card.querySelector(".probePreview");
    if (probe && entry) {
      preview ??= el(card, "div", undefined, "probePreview");
      const text = debugValue(entry.value);
      if (preview.textContent !== text) preview.textContent = text;
      preview.title =
        t("直近の値", "Latest value") + " · " + text + " · ×" + entry.count;
    } else preview?.remove();
  }

  for (const path of $("wires").children) {
    const { source, target } = path.dataset;
    if (dbg.open) path.classList.remove("flow");
    path.classList.toggle(
      "debugEdge",
      !!(
        dbg.open &&
        source &&
        target &&
        dbg.edges.has(debugKey(graph, [source, target]))
      ),
    );
  }
}

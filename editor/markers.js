function paintTransferPath(path, index, count) {
  path.classList.toggle("debugEdge", !!count);
  let hint = path.querySelector("title.transferHint");
  if (count) {
    if (path.dataset.transfers !== String(count)) path.dataset.transfers = count;
    const label = t("入力 " + (index + 1) + " · 通過回数 " + count + (dbg.transfersTruncated ? " 回以上" : " 回"),
      "Input " + (index + 1) + " · Transfers " + (dbg.transfersTruncated ? "at least " : "") + count);
    if (!hint) {
      hint = document.createElementNS(path.namespaceURI, "title");
      hint.classList.add("transferHint");
      path.prepend(hint);
    }
    if (hint.textContent !== label) hint.textContent = label;
    return label;
  } else {
    hint?.remove();
    if (path.hasAttribute("data-transfers")) delete path.dataset.transfers;
  }
  return null;
}

// Input sockets receive pointer events even when their SVG wires do not.
// Retain port names, source IDs and operation-specific hints on every repaint.
const debugPinTitles = new WeakMap();
function paintTransferPin(pin, label) {
  const original = debugPinTitles.get(pin);
  if (!label) {
    if (!original) return;
    pin.title = original.title;
    if (original.description === null) pin.removeAttribute("aria-description");
    else pin.setAttribute("aria-description", original.description);
    debugPinTitles.delete(pin);
    return;
  }
  const base = original || {title:pin.title, description:pin.getAttribute("aria-description")};
  if (!original) debugPinTitles.set(pin, base);
  const title = base.title + "\n" + label;
  if (pin.title !== title) pin.title = title;
  if (pin.hasAttribute("aria-label")) {
    const text = [base.description, label].filter(Boolean).join(" · ");
    if (pin.getAttribute("aria-description") !== text) pin.setAttribute("aria-description", text);
  }
}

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

  const observed = new Map();
  for (const path of $("wires").children) {
    const { source, target } = path.dataset;
    if (dbg.open) path.classList.remove("flow");
    const index = Number(path.dataset.index);
    const count = dbg.open && source && target && Number.isInteger(index) &&
      dbg.transferCounts.get(debugKey(graph, [source, target, index]));
    const label = paintTransferPath(path, index, count);
    if (label) {
      if (!observed.has(target)) observed.set(target, new Map());
      observed.get(target).set(index, label);
    }
  }
  for (const card of $("nodes").children) {
    const labels = observed.get(card.dataset.id);
    for (const pin of card.querySelectorAll(":scope > .pin[data-index]"))
      paintTransferPin(pin, labels?.get(Number(pin.dataset.index)));
  }
  paintInnerObservations();
}

// Switching a branch or step replaces only the preview, not the outer diagram.
function paintInnerObservations() {
  paintInnerCounts();
  paintInnerDebug();
}

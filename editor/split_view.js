// Keep the same diagram and panel DOM, graph identity, worker and undo stack.
// Do not let an edit replace controls whose draft values have not been applied.
function splitView() {
  return document.querySelector("main").classList.contains("splitView");
}
function diagramActive() {
  return $("dashboard").hidden || (splitView() && !document.querySelector("main > section").inert);
}
function diagramAccess(pending) {
  const panel = !$("dashboard").hidden;
  const locked = panel && (!splitView() || pending || !!job);
  for (const part of document.querySelectorAll("main > :not(#dashboard)"))
    part.inert = locked;
  document.querySelector("main").classList.toggle("pendingPanel", panel && pending);
  if (locked) {
    $("menu").hidden = true;
    if (wire) {
      wire = null;
      draw();
    }
  }
}

function showDashboard(open, split = false) {
  const wasSplit = splitView(), panel = $("dashboard");
  if (composing || dbg.worker || $("caseFrame") || drag ||
      (open === !panel.hidden && split === wasSplit)) return;
  if (!open && !commitPanel()) return;
  if (open && dbg.open) debugSetOpen(false);
  $("menu").hidden = true;
  if (wire) {
    wire = null;
    draw();
  }
  const canvas = $("canvas"), width = canvas.clientWidth, height = canvas.clientHeight;
  // Read the old bounds before hiding or resizing the panel.
  const previous = panel.querySelector(".freePanel");
  rememberPanelViewport(previous);
  if (previous) previous.panelOwner = null;
  panel.hidden = !open;
  document.querySelector("main").classList.toggle("splitView", split);
  diagramAccess(false);
  $("diagram").setAttribute("aria-pressed", String(!open));
  $("front").setAttribute("aria-pressed", String(open && !split));
  $("split").setAttribute("aria-pressed", String(split));
  dashboard();
  if (split !== wasSplit) {
    // Preserve the world point under the center and the user's zoom.
    dx += (canvas.clientWidth - width) / 2;
    dy += (canvas.clientHeight - height) / 2;
    transform();
  }
}
function focusDebugDiagram() {
  if (splitView() && diagramActive()) showDashboard(false);
  return $("dashboard").hidden;
}

// Panel movement is a layout-only edit. Keep the active controls, drafts,
// diagram selection and last run alive while updating undo and recovery.
function bindPanelMove(card, node) {
  if (card.querySelector(":scope > .panelMove")) return;
  const body = card.closest(".dash-body");
  const owner = project, id = node.id, kind = op(node);
  const handle = el(card, "button", "⠿", "panelMove");
  card.prepend(handle);
  handle.type = "button";
  handle.title = t("ドラッグまたは矢印キーで移動", "Move by dragging or with arrow keys") + " · " + id;
  handle.setAttribute("aria-label", handle.title);
  handle.disabled = !!job || !!dbg.worker || !!wire;

  function ready() {
    return handle.isConnected && body.classList.contains("freePanel") && !$("dashboard").hidden &&
      livePanelTerminal(owner, node, id, kind);
  }
  function candidate(x, y) {
    const snap = v => Math.max(0, Math.round(v / 16) * 16);
    const point = {x:snap(x), y:snap(y)};
    const valid = panelPointValid(point) && !panelCards(body).some(other =>
      other !== card && Math.abs(other.offsetLeft - point.x) < panelCell.w &&
      Math.abs(other.offsetTop - point.y) < panelCell.h);
    return {point, valid};
  }
  function commit({point, valid}) {
    if (!valid || !ready() || (point.x === card.offsetLeft && point.y === card.offsetTop)) return;
    const old = snapshot();
    try {
      savePanelPosition(id, point);
    } catch (error) {
      fail(error.message);
      return;
    }
    record(undo, old);
    redo = [];
    dirty = true;
    $("undo").disabled = false;
    $("redo").disabled = true;
    scheduleRecovery();
    positionPanelCards(body);
    card.scrollIntoView({block:"nearest", inline:"nearest"});
  }

  let moving = false;
  handle.onkeydown = event => {
    if (moving || event.defaultPrevented || event.isComposing || event.keyCode === 229 ||
        event.ctrlKey || event.metaKey || event.altKey || event.shiftKey || !ready()) return;
    const step = {ArrowUp:[0,-16], ArrowDown:[0,16], ArrowLeft:[-16,0], ArrowRight:[16,0]}[event.key];
    if (!Array.isArray(step)) return;
    event.preventDefault();
    event.stopPropagation();
    commit(candidate(card.offsetLeft + step[0], card.offsetTop + step[1]));
  };

  handle.onpointerdown = down => {
    if (moving || !down.isPrimary || down.button !== 0 || down.defaultPrevented || !ready()) return;
    const pointer = down.pointerId;
    const events = new AbortController();
    const opts = {capture:true, signal:events.signal};
    const dx = card.offsetLeft - down.clientX - body.scrollLeft;
    const dy = card.offsetTop - down.clientY - body.scrollTop;
    const preview = el(body, "div", undefined, "panelMovePreview");
    preview.setAttribute("aria-hidden", "true");
    preview.style.width = card.offsetWidth + "px";
    preview.style.height = card.offsetHeight + "px";
    preview.hidden = true;
    moving = true;
    function finish() {
      moving = false;
      events.abort();
      preview.remove();
      if (handle.hasPointerCapture(pointer)) handle.releasePointerCapture(pointer);
    }
    function target(e) {
      return candidate(e.clientX + dx + body.scrollLeft, e.clientY + dy + body.scrollTop);
    }
    handle.setPointerCapture(pointer);
    handle.addEventListener("pointermove", e => {
      if (e.pointerId !== pointer) return;
      if (!ready()) return finish();
      const {point, valid} = target(e);
      preview.hidden = false;
      preview.classList.toggle("blocked", !valid);
      preview.style.left = point.x + "px";
      preview.style.top = point.y + "px";
      preview.textContent = valid ? point.x + ", " + point.y : t("移動不可", "Blocked");
    }, opts);
    handle.addEventListener("pointerup", e => {
      if (e.pointerId !== pointer) return;
      const next = target(e);
      finish();
      if (Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) >= 6) commit(next);
    }, opts);
    for (const type of ["pointercancel", "lostpointercapture"])
      document.addEventListener(type, e => { if (e.pointerId === pointer) finish(); }, opts);
    window.addEventListener("blur", finish, {signal:events.signal});
    document.addEventListener("keydown", e => {
      if (e.key !== "Escape" || e.isComposing || composing || e.keyCode === 229) return;
      e.preventDefault();
      e.stopPropagation();
      finish();
    }, opts);
  };
}

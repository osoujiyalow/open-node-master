// Selection is transient. Only commit on release, never through change() or history.
const armLoopDrawing = (() => {
  const canvas = $("canvas");
  let gesture, armed;
  const dismissals = new WeakSet();
  function blocked() {
    return (armed && (job || dbg.worker || armed.graph !== current())) || composing || drag || wire || $("caseFrame") || !diagramActive() ||
      !$("menu").hidden || document.querySelector("dialog[open]") ||
      dbg.state === "running" || dbg.state === "paused";
  }
  function cancel() {
    if (armed) {
      armed.prompt.remove();
      armed = null;
      delete canvas.dataset.drawLoop;
    }
    if (!gesture) return;
    const { pointer, overlay, cards } = gesture;
    gesture = null;
    overlay?.remove();
    for (const card of cards) card.classList.remove("marqueeHit");
    canvas.classList.remove("marqueeActive");
    if (canvas.hasPointerCapture(pointer)) canvas.releasePointerCapture(pointer);
  }
  // The menu closes at document capture. Its dismissal must not also select nodes.
  window.addEventListener("pointerdown", e => {
    if (!$("menu").hidden) dismissals.add(e);
    if (gesture && e.pointerId !== gesture.pointer) cancel();
    if (armed && (e.button !== 0 || !e.target.matches("#canvas, #world, #wires, #nodes, #annotations"))) cancel();
  }, true);
  canvas.addEventListener("pointerdown", e => {
    if (wire || e.button !== 0 || (!armed && !e.shiftKey) || e.altKey || e.defaultPrevented ||
        !e.target.matches("#canvas, #world, #wires, #nodes, #annotations")) return;
    e.stopImmediatePropagation();
    if (gesture || dismissals.has(e) || blocked() || e.isPrimary === false) return cancel();
    e.preventDefault();
    // A synthetic event may have no active pointer to capture.
    try { canvas.setPointerCapture(e.pointerId); } catch { return cancel(); }
    gesture = {
      pointer: e.pointerId, x: e.clientX, y: e.clientY, graph: current(),
      cards: [...$("nodes").children], base: !armed && (e.ctrlKey || e.metaKey) ? new Set(selected) : new Set(),
    };
  }, true);

  function update(e) {
    if (blocked() || gesture.graph !== current() ||
        gesture.cards.some(card => card.parentNode !== $("nodes"))) {
      cancel();
      return;
    }
    const g = gesture;
    if (!g.overlay && Math.hypot(e.clientX - g.x, e.clientY - g.y) < 4) return;
    if (!g.overlay) {
      g.overlay = el(canvas, "div");
      g.overlay.id = "selectionMarquee";
      g.overlay.setAttribute("aria-hidden", "true");
      canvas.classList.add("marqueeActive");
    }
    // Client-space bounds already include canvas pan, zoom and expanded loop geometry.
    const rect = canvas.getBoundingClientRect();
    const left = Math.max(rect.left, Math.min(g.x, e.clientX));
    const top = Math.max(rect.top, Math.min(g.y, e.clientY));
    const right = Math.min(rect.right, Math.max(g.x, e.clientX));
    const bottom = Math.min(rect.bottom, Math.max(g.y, e.clientY));
    Object.assign(g.overlay.style, {
      left: left - rect.left + "px", top: top - rect.top + "px",
      width: right - left + "px", height: bottom - top + "px",
    });
    const next = new Set(g.base);
    for (const card of g.cards) {
      const bounds = card.getBoundingClientRect();
      if (bounds.left >= left && bounds.right <= right && bounds.top >= top && bounds.bottom <= bottom)
        next.add(card.dataset.id);
      card.classList.toggle("marqueeHit", next.has(card.dataset.id));
    }
    return next;
  }
  window.addEventListener("pointermove", e => {
    if (!gesture || gesture.pointer !== e.pointerId) return;
    e.stopImmediatePropagation();
    update(e);
  }, true);
  window.addEventListener("pointerup", e => {
    if (!gesture || gesture.pointer !== e.pointerId) return;
    e.stopImmediatePropagation();
    const kind = armed?.kind;
    const next = update(e);
    cancel();
    if (kind) {
      // Pass the rectangle as a draft. Escape and invalid plans must not
      // replace the previous selection or add an entry to the undo stack.
      if (next && kind === "sequence") openSequenceWrap(next);
      else if (next && kind === "branch") openBranchWrap(next);
      else if (next) openLoopWrap(kind, next);
      return;
    }
    if (!next || (selected.size === next.size && [...next].every(id => selected.has(id)))) return;
    selected = next;
    for (const card of $("nodes").children)
      card.classList.toggle("selected", selected.has(card.dataset.id));
    inspect();
    renderTree();
  }, true);
  for (const type of ["pointercancel", "lostpointercapture"])
    canvas.addEventListener(type, e => {
      if (gesture?.pointer === e.pointerId) cancel();
    });
  for (const type of ["blur", "resize"]) window.addEventListener(type, cancel);
  document.addEventListener("compositionstart", cancel, true);
  // A key that cancels the preview must not edit the old selection.
  // Consume auto-repeat as well, until the same physical key is released.
  const consumed = new Set();
  window.addEventListener("keyup", e => consumed.delete(e.code || e.key), true);
  window.addEventListener("blur", () => consumed.clear());
  window.addEventListener("keydown", e => {
    if (["Shift", "Control", "Meta", "Alt"].includes(e.key)) return;
    const key = e.code || e.key;
    if (!gesture && !armed && !(e.repeat && consumed.has(key))) return;
    cancel();
    if (composing || e.isComposing || e.keyCode === 229) return;
    consumed.add(key);
    e.preventDefault();
    e.stopImmediatePropagation();
  }, true);
  canvas.addEventListener("wheel", e => {
    if (!gesture) return;
    e.preventDefault();
    e.stopImmediatePropagation();
  }, { capture: true, passive: false });

  return kind => {
    if (blocked() || gesture || job || dbg.worker || !["for_loop", "while_loop", "sequence", "branch"].includes(kind)) return;
    cancel();
    const name = kind === "for_loop" ? "For" : kind === "while_loop" ? "While" :
      kind === "branch" ? t("ケース分岐", "Case structure") : t("順次領域", "Sequence");
    const prompt = el(canvas, "div", name + t(" · 空白からドラッグして処理を囲む　Esc で取消",
      " · Drag from empty space around nodes · Esc to cancel"));
    prompt.id = "drawLoopHint";
    prompt.setAttribute("role", "status");
    canvas.dataset.drawLoop = kind;
    armed = {kind, prompt, graph:current()};
  };
})();

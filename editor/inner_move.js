// Keep a pointer gesture local to the expanded body. The floating copy cannot
// stretch the scroll area, alter hit tests, or change any saved positions.
function bindInnerMove(b, stage, loop, body, child) {
  b.style.touchAction = "none";
  b.addEventListener("pointerdown", down => {
    if (down.button !== 0 || !down.isPrimary || down.defaultPrevented ||
        composingPresses.has(b) || !ready()) return;
    const id = down.pointerId;
    const events = new AbortController();
    const capture = {capture:true, signal:events.signal};
    const left = parseFloat(b.style.left), top = parseFloat(b.style.top);
    const start = local(down);
    const offsetX = start.x - left, offsetY = start.y - top;
    let preview;

    function ready() {
      return !composing && !wire && !drag && !job && !dbg.worker &&
        b.isConnected && b.parentNode === stage && loopExpanded(loop) &&
        !stage.closest(".choosingInnerWire") && !document.querySelector("dialog[open]");
    }
    function local(e) {
      const rect = stage.getBoundingClientRect();
      const sx = rect.width / stage.offsetWidth, sy = rect.height / stage.offsetHeight;
      return {x:(e.clientX - rect.left) / sx, y:(e.clientY - rect.top) / sy, sx, sy};
    }
    function finish(suppress) {
      events.abort();
      preview?.remove();
      if (b.hasPointerCapture(id)) b.releasePointerCapture(id);
      if (!suppress) return;
      // A click following a captured drag can target the canvas after redraw.
      // Suppress only that gesture, leaving the next press and keyboard intact.
      const guard = new AbortController();
      const options = {capture:true, signal:guard.signal};
      window.addEventListener("pointerdown", () => guard.abort(), options);
      window.addEventListener("click", e => {
        if (!e.detail || (e.pointerId !== undefined && e.pointerId !== id)) return;
        guard.abort();
        e.preventDefault();
        e.stopImmediatePropagation();
      }, options);
    }
    function cancel() { finish(true); }
    window.addEventListener("pointermove", e => {
      if (e.pointerId !== id) return;
      if (e.buttons !== 1 || e.defaultPrevented || !ready()) return cancel();
      if (!preview) {
        if (Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < 4) return;
        try { b.setPointerCapture(id); } catch { return cancel(); }
        preview = b.cloneNode(true);
        preview.removeAttribute("id");
        preview.removeAttribute("data-body-id");
        preview.classList.add("innerMovePreview");
        preview.setAttribute("aria-hidden", "true");
        preview.inert = true;
        Object.assign(preview.style, {position:"fixed", pointerEvents:"none",
          zIndex:"9999", margin:"0", opacity:".85", transformOrigin:"0 0"});
        document.body.append(preview);
      }
      const {sx, sy} = local(e);
      preview.style.left = (e.clientX - offsetX * sx) + "px";
      preview.style.top = (e.clientY - offsetY * sy) + "px";
      preview.style.transform = "scale(" + sx + "," + sy + ")";
    }, capture);
    window.addEventListener("pointerup", e => {
      if (e.pointerId !== id) return;
      if (e.button !== 0 || e.defaultPrevented || !ready()) return cancel();
      if (!preview) return finish(false);
      const pos = local(e);
      finish(true);
      try {
        moveInnerBlock(loop, body, child, pos.x - offsetX, pos.y - offsetY);
      } catch (error) {
        fail(error.message);
      }
    }, capture);
    for (const type of ["pointercancel", "lostpointercapture"])
      window.addEventListener(type, e => {
        if (e.pointerId === id && (type === "pointercancel" || e.target === b)) cancel();
      }, capture);
    window.addEventListener("keydown", e => {
      if (e.key !== "Escape" || composing || e.isComposing || e.keyCode === 229) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      cancel();
    }, capture);
    window.addEventListener("blur", cancel, {signal:events.signal});
    window.addEventListener("compositionstart", cancel, capture);
    const redraw = new MutationObserver(() => { if (!b.isConnected) cancel(); });
    redraw.observe($("nodes"), {childList:true, subtree:true});
    events.signal.addEventListener("abort", () => redraw.disconnect(), {once:true});
  });
}

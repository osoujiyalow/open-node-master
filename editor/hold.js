// UI-002 / UI-020. One gesture owns the pressed state. Release it before
// replacing the panel so a pending press cannot survive a redraw.
function bindHold(button, notify) {
  let active;
  button.type = "button";
  button.style.touchAction = "none";
  button.setAttribute("aria-pressed", "false");

  function release() {
    if (!active) return;
    const {pointer, listeners, disabled} = active;
    active = undefined;
    listeners.abort();
    disabled.disconnect();
    button.setAttribute("aria-pressed", "false");
    if (pointer !== undefined && button.hasPointerCapture(pointer))
      button.releasePointerCapture(pointer);
    notify(false);
  }

  function blocked() {
    return composing || !button.isConnected || button.matches(":disabled") ||
      button.getAttribute("aria-disabled") === "true";
  }

  function press(pointer, key) {
    const listeners = new AbortController();
    const {signal} = listeners;
    const capture = {signal, capture:true};
    const disabled = new MutationObserver(release);
    disabled.observe(button, {attributes:true, attributeFilter:["disabled", "aria-disabled"]});
    active = {pointer, listeners, disabled};
    button.addEventListener("blur", release, {signal});
    window.addEventListener("blur", release, {signal});
    window.addEventListener("pagehide", release, {signal});
    document.addEventListener("visibilitychange", () => {
      if (document.hidden) release();
    }, {signal});
    document.addEventListener("compositionstart", release, capture);
    window.addEventListener("keydown", event => {
      if (event.key === "Escape") {
        event.preventDefault();
        release();
      }
    }, capture);
    if (pointer !== undefined) {
      const finish = event => { if (event.pointerId === pointer) release(); };
      window.addEventListener("pointerup", finish, capture);
      window.addEventListener("pointercancel", finish, capture);
      button.addEventListener("lostpointercapture", finish, {signal});
    } else {
      window.addEventListener("keyup", event => {
        if (event.key !== key) return;
        event.preventDefault();
        release();
      }, capture);
    }
    button.setAttribute("aria-pressed", "true");
    notify(true);
  }

  button.addEventListener("pointerdown", event => {
    if (event.defaultPrevented || active || blocked() || event.button !== 0 ||
        (event.isTrusted && !event.isPrimary)) return;
    event.preventDefault();
    button.focus({preventScroll:true});
    if (blocked()) return;
    try { button.setPointerCapture(event.pointerId); }
    catch { /* Window listeners still handle release without capture. */ }
    press(event.pointerId);
  });
  button.addEventListener("keydown", event => {
    if (event.defaultPrevented || event.isComposing || event.keyCode === 229 ||
        event.altKey || event.ctrlKey || event.metaKey || blocked() ||
        (event.key !== " " && event.key !== "Enter")) return;
    event.preventDefault();
    if (!event.repeat && !active) press(undefined, event.key);
  });
  // Pointer and keyboard transitions already handled the entire gesture.
  button.addEventListener("click", event => {
    event.preventDefault();
    event.stopPropagation();
  });
  return release;
}
const lockedSwitches = new WeakSet();
function setupHold(row, node, field) {
  const bar = el(row, "div", undefined, "holdControls");
  const hold = el(bar, "button", t("押している間オン", "Hold for ON"), "holdButton");
  const lock = button(bar, t("操作ロック", "Lock input"), () => {
    if (job || composing || !lock.isConnected) return;
    release();
    if (lockedSwitches.has(node)) lockedSwitches.delete(node);
    else lockedSwitches.add(node);
    refresh();
  }, "lockInput");
  el(row, "small", t("押しながら R で今回だけオンにして適用・実行",
    "Hold and press R to apply and run with this input ON once."));
  let pressed = false;
  function refresh() {
    const locked = lockedSwitches.has(node);
    lock.disabled = !!job;
    lock.setAttribute("aria-pressed", String(locked));
    field.disabled = !!job || locked || pressed;
    hold.disabled = !!job || locked || (field.checked && !pressed);
  }
  const release = bindHold(hold, down => {
    pressed = down;
    field.checked = down;
    field.disabled = !!job || lockedSwitches.has(node) || down;
    hold.dispatchEvent(new CustomEvent("onm-hold", {detail:down, bubbles:true}));
  });
  field.addEventListener("input", refresh);
  hold.addEventListener("keydown", e => {
    if (!pressed || job || composing || e.repeat || e.isComposing || e.keyCode === 229 ||
        e.ctrlKey || e.metaKey || e.altKey || e.key.toLowerCase() !== "r") return;
    e.preventDefault();
    e.stopPropagation();
    dashboardApply(true);
  });
  refresh();
  return {release, active:() => pressed};
}

function heldSummary(ids) {
  return t("今回だけオン", "ON for this run") + " · " + ids.join(", ");
}

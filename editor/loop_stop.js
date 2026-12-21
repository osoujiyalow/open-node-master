// Open the existing frame controls. Only the frame's Apply action changes the loop.
function drawLoopStop(card, n, body) {
  const kind = op(n);
  if (!body || !loopExpanded(n) || (kind !== "for_loop" && kind !== "while_loop")) return;
  const active = usesLoopStop(n);
  const id = body.stop || t("未設定", "Not set");
  const help = active
    ? t("真で停止 · 停止条件 ", "Stop if true · Condition ") + id +
      (kind === "while_loop" ? t(" · 反復上限 ", " · Iteration limit ") + n.op.while_loop.max_iterations : "")
    : t("早期終了を設定（現在は無効）", "Configure early exit (currently off)");
  const control = el(card, "button", undefined, "loopStopButton");
  control.type = "button";
  control.disabled = !!wire;
  control.dataset.active = String(active);
  control.title = help;
  control.setAttribute("aria-label", help);
  el(control, "b", active ? t("真で停止", "Stop if true") : t("早期終了", "Early exit"));
  el(control, "small", active ? id : t("無効", "Off"));
  control.onpointerdown = control.ondblclick = e => e.stopPropagation();
  control.oncontextmenu = control.ondrop = e => {
    e.preventDefault();
    e.stopPropagation();
  };
  control.onclick = e => {
    e.stopPropagation();
    if (e.defaultPrevented || composing || drag || wire || !control.isConnected ||
        !loopExpanded(n) || node(n.id) !== n || op(n) !== kind || frameTarget(n, 0) !== body ||
        $("caseFrame") || !$("dashboard").hidden || document.querySelector("dialog[open]")) return;
    openFrame(n);
    if (activeLoop() === n) $(usesLoopStop(n) ? "frameStop" : "frameEarlyExit")?.focus();
  };
}

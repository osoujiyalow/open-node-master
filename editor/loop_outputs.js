// Keep availability aligned with the parent graph's For-loop context menu.
function drawLoopOutputs(card, n) {
  if (scope || !n?.op?.for_loop || !loopExpanded(n) || node(n.id) !== n) return;
  const body = lookup(n.op.for_loop.body);
  if (!body) return;

  function outputButton(cls, label, help, action) {
    const control = el(card, "button", label, cls);
    control.type = "button";
    control.disabled = !!wire;
    control.title = help;
    control.setAttribute("aria-label", help);
    control.onpointerdown = control.ondblclick = e => e.stopPropagation();
    control.oncontextmenu = control.ondrop = e => {
      e.preventDefault();
      e.stopPropagation();
    };
    control.onclick = e => {
      e.stopPropagation();
      if (e.defaultPrevented || composing || drag || wire || scope || !control.isConnected ||
          !loopExpanded(n) || node(n.id) !== n || !n.op.for_loop ||
          lookup(n.op.for_loop.body) !== body || $("caseFrame") || !$("dashboard").hidden ||
          document.querySelector("dialog[open]")) return;
      try {
        action(n);
      } catch (error) {
        fail(error.message);
      }
    };
    return control;
  }

  if (canShowLoopHistory(n)) {
    outputButton("loopHistoryButton", t("履歴", "History"),
      t("反復履歴を表示", "Show iteration history"), showLoopHistory);
  }
  outputButton("loopCollectButton", t("条件収集", "Collect"),
    t("条件付きで値を収集", "Collect values conditionally"), openCollection)
    .setAttribute("aria-haspopup", "dialog");
}

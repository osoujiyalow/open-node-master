// Capture only in debug mode. Otherwise the existing disconnect/remove
// handlers retain the same mouse and keyboard gestures.
function bindInnerMenu(b, loop, body, child) {
  const graph = ref(body), id = child.id, key = debugKey(graph, id);
  const edit = b.oncontextmenu;
  let composingPress = false;
  b.addEventListener("pointerdown", () => { composingPress = composing; }, true);
  b.addEventListener("contextmenu", open, true);
  b.addEventListener("keydown", e => {
    if (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10")) open(e);
  }, true);

  function ready() {
    return dbg.open && dbg.state !== "running" && !composing && !job && !drag && !wire && b.isConnected &&
      !$("caseFrame") && $("dashboard").hidden && $("menu").hidden &&
      !b.closest(".choosingInnerWire") && !document.querySelector(".innerMovePreview,.innerDragPreview") &&
      loopExpanded(loop) && node(loop.id) === loop && same(body, graph) &&
      frameTarget(loop, 0) === body && defs().filter(d => same(d, graph)).length === 1 &&
      id.trim() && child.id === id && debugNode(graph, id) === child &&
      body.graph.nodes.filter(n => n.id === id).length === 1;
  }
  function canEdit() {
    if (!edit || dbg.worker || !canEditInnerLoop(loop, body)) return false;
    if (child.inputs?.some(Boolean))
      return child.inputs.some(input => body.graph.nodes.some(n => n.id === input));
    return canRemoveInnerNode(loop, body, child);
  }
  function open(e) {
    const blocked = e.type === "contextmenu" && composingPress;
    composingPress = false;
    if (!dbg.open && !blocked) return;
    e.stopImmediatePropagation();
    if (e.defaultPrevented) return;
    e.preventDefault();
    if (blocked || e.repeat || e.isComposing || e.keyCode === 229 ||
        (e.type === "keydown" && (document.activeElement !== b || e.altKey || e.ctrlKey || e.metaKey)) ||
        !ready() || document.querySelector("dialog[open]") || $("innerDebugMenu")) return;

    b.focus({preventScroll:true});
    const dialog = el(document.body, "dialog");
    dialog.id = "innerDebugMenu";
    dialog.setAttribute("aria-labelledby", "innerDebugTitle");
    el(dialog, "h2", t("枠内のデバッグ", "Debug loop node")).id = "innerDebugTitle";
    el(dialog, "p", graph.id + " v" + graph.version + " / " + id);
    if (!ownsLoopBody(loop, body))
      el(dialog, "p", t("共有本体の設定と履歴は呼び出し元すべてに共通です。",
        "Settings and history for this shared body cover all callers."));
    function close() {
      dialog.close();
      if (b.isConnected && !document.querySelector("dialog[open]")) b.focus({preventScroll:true});
    }
    function action(name, label, run) {
      const control = button(dialog, label, event => {
        if (composing || !dialog.open || event.defaultPrevented) return;
        const valid = ready();
        close();
        if (valid && ready()) run(event);
      });
      control.id = name;
      return control;
    }
    const breakpoint = dbg.breaks.has(key), probe = dbg.probes.has(key);
    const first = action("innerBreakpoint", breakpoint ? t("停止点を解除", "Remove breakpoint") :
      t("停止点を設定", "Set breakpoint"), () => debugToggle("breakpoint", graph, id));
    first.setAttribute("aria-pressed", String(breakpoint));
    action("innerProbe", probe ? t("プローブを解除", "Remove probe") : t("プローブを設定", "Set probe"),
      () => debugToggle("probe", graph, id)).setAttribute("aria-pressed", String(probe));
    if (probe && dbg.state !== "running")
      action("innerHistory", t("プローブ履歴", "Probe history"), () => {
        const entry = dbg.probes.get(key);
        if (entry && dbg.state !== "running") openProbeHistory(entry);
      });
    if (canEdit())
      action("innerEdit", child.inputs?.some(Boolean) ? t("入力配線を解除…", "Disconnect input…") :
        t("ノードを削除…", "Remove node…"), event => {
        if (canEdit()) edit.call(b, event);
      });
    button(dialog, t("閉じる", "Close"), () => {
      if (!composing) close();
    }).id = "innerDebugClose";
    dialog.oncancel = event => {
      event.preventDefault();
      if (!composing) close();
    };
    dialog.onclose = () => dialog.remove();
    dialog.showModal();
    first.focus();
  }
}

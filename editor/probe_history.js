// DBG-009. Inspect a committed firing without issuing a debugger command.
function openProbeHistory(entry) {
  if (composing || dbg.state === "running" || $("probeHistory") || document.querySelector("dialog[open]")) return;
  const {graph, id} = entry;
  const key = debugKey(graph, id);
  const count = dbg.values.get(key)?.count || 0;
  const owner = project, run = dbg.transferRun;
  const dialog = el(document.body, "dialog");
  dialog.id = "probeHistory";
  dialog.setAttribute("aria-labelledby", "probeTitle");
  el(dialog, "h2", t("プローブ履歴", "Probe history")).id = "probeTitle";
  const location = graph ? graph.id + " v" + graph.version : t("メイン", "Main");
  el(dialog, "p", location + " / " + id + t(" · 発火回数 ", " · Firings ") + count);
  const tools = el(dialog, "div", undefined, "probeTools");
  const input = el(el(tools, "label", t("発火番号", "Firing number")), "input");
  input.id = "probeFiring";
  input.type = "number";
  input.min = "1";
  input.step = "1";
  input.value = String(count || 1);
  button(tools, t("確認", "Inspect"), inspect).id = "probeInspect";
  const snapshot = el(dialog, "div");
  snapshot.id = "probeSnapshot";
  snapshot.setAttribute("role", "status");
  el(dialog, "p", t("記録済みの値だけを表示します。履歴の保持件数には上限があり、大きな値は一部を省略します。",
    "Only recorded values are shown. History is limited and large values may be shortened."));
  button(dialog, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "probeClose";

  function inspect() {
    if (composing || !dialog.open) return;
    if (owner !== project || run !== dbg.transferRun || dbg.state === "running") {
      dialog.close();
      return;
    }
    const firing = input.valueAsNumber;
    if (!Number.isSafeInteger(firing) || firing < 1 || !/^\d+$/.test(input.value)) {
      snapshot.dataset.state = "invalid";
      snapshot.textContent = t("発火番号には1以上の整数を入力してください。", "Enter a positive integer firing number.");
      return;
    }
    const {state, event} = probeSnapshot(key, firing);
    snapshot.dataset.state = state;
    snapshot.replaceChildren();
    const prefix = "#" + firing + " · ";
    if (state === "pending") {
      snapshot.textContent = prefix + t("未発火", "Pending · no committed firing");
    } else if (state === "expired") {
      snapshot.textContent = prefix + t("履歴失効", "History expired");
    } else {
      el(snapshot, "p", prefix + t("フレーム ", "Frame ") + event.frame +
        t(" · 型 ", " · Type ") + str(event.output_type));
      el(snapshot, "code", debugValue(event.value));
    }
  }
  input.onkeydown = e => {
    if (e.key !== "Enter" || composing || e.isComposing || e.keyCode === 229 || e.defaultPrevented) return;
    e.preventDefault();
    inspect();
  };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => dialog.remove();
  dialog.showModal();
  inspect();
  input.focus();
}

// Each worker message counts locally. Anchor its firings to the previous
// total before debugMessage merges the latest values from the same batch.
function acceptProbeHistory(data) {
  if (data.historyDropped) {
    dbg.history = [];
    dbg.historyBytes = 0;
  }
  for (const {event, bytes} of data.history || []) {
    const key = debugKey(event.graph,event.id);
    const firing = event.count + (dbg.values.get(key)?.count || 0);
    dbg.history.push({key, firing, event, bytes});
    dbg.historyBytes += bytes;
    while (dbg.history.length > 1024 || dbg.historyBytes > 2097152)
      dbg.historyBytes -= dbg.history.shift().bytes;
  }
}
function probeSnapshot(key, firing) {
  const latest = dbg.values.get(key);
  if (!latest || firing > latest.count) return {state:"pending"};
  // Latest values already live in the watch table outside the rolling log.
  const event = firing === latest.count ? latest :
    dbg.history.find(item => item.key === key && item.firing === firing)?.event;
  return event ? {state:"observed", event} : {state:"expired"};
}

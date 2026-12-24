// Recorded transfers only. Playback neither opens a project nor invokes nodes.
function openTransfers() {
  if (composing || $("transferDialog") || document.querySelector("dialog[open]")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "transferDialog";
  dialog.setAttribute("aria-labelledby", "transferTitle");
  const header = el(dialog, "div", undefined, "transferHeader");
  el(header, "h2", t("転送記録の再生", "Replay transfers")).id = "transferTitle";
  button(header, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "transferClose";
  const tools = el(dialog, "div", undefined, "transferTools");
  const file = el(el(tools, "label", t("転送記録（JSON）", "Transfer trace (JSON)")), "input");
  file.id = "transferFile";
  file.type = "file";
  file.accept = ".json,application/json";
  const partial = dbg.transfersTruncated || dbg.state !== "done";
  const snapshot = dbg.transferRun && dbg.calls.length ? new File([JSON.stringify({
    run_id:dbg.transferRun, incomplete:partial, events:dbg.transfers
  })], partial ? "transfers-partial.json" : "transfers.json", {type:"application/json"}) : null;
  let selected = snapshot;
  const restore = button(tools, t("デバッグ記録に戻る", "Debugger snapshot"), () => {
    if (composing || !dialog.open) return;
    file.value = "";
    selected = snapshot;
    loadTrace();
  });
  restore.id = "transferRestore";
  restore.disabled = !snapshot;
  const save = button(tools, t("記録を保存", "Save events"), async () => {
    if (composing || !dialog.open || !snapshot || selected !== snapshot) return;
    const bytes = await snapshot.arrayBuffer();
    if (dialog.open && selected === snapshot) downloadBytes(bytes, snapshot.name);
  });
  save.id = "transferSave";
  save.disabled = !snapshot;
  const sourceLabel = el(dialog, "p");
  sourceLabel.id = "transferSource";
  const speed = el(el(tools, "label", t("再生倍率", "Speed")), "input");
  speed.id = "transferSpeed";
  speed.type = "number";
  speed.step = "any";
  speed.value = "1";
  const play = button(tools, "", toggle);
  play.id = "transferPlay";
  const step = button(tools, t("1件進む", "Step"), () => {
    if (!dialog.open || composing || step.disabled) return;
    elapsed = BigInt(data.events[cursor++].at_ns);
    update();
  });
  step.id = "transferStep";
  const reset = button(tools, t("先頭に戻る", "Reset"), () => {
    if (!dialog.open || composing || reset.disabled) return;
    rewind();
    update();
  });
  reset.id = "transferReset";
  const error = el(dialog, "p");
  error.id = "transferError";
  error.setAttribute("role", "alert");
  const warning = el(dialog, "p", t("記録は不完全です。記録にない配線でも転送が行われた可能性があります。",
    "Incomplete trace. Unrecorded wires may also have carried data."));
  warning.id = "transferWarning";
  const status = el(dialog, "p");
  status.id = "transferStatus";
  status.setAttribute("role", "status");
  const current = el(dialog, "p");
  current.id = "transferCurrent";
  const pager = el(dialog, "div", undefined, "transferPager");
  const prev = button(pager, t("前へ", "Previous"), () => {
    if (!composing && !prev.disabled) draw(start - size);
  });
  prev.id = "transferPrev";
  const page = el(pager, "span");
  page.id = "transferPage";
  page.setAttribute("aria-live", "polite");
  const next = button(pager, t("次へ", "Next"), () => {
    if (!composing && !next.disabled) draw(start + size);
  });
  next.id = "transferNext";
  const table = el(dialog, "table", undefined, "transferTable");
  table.setAttribute("aria-labelledby", "transferTitle");
  const head = el(el(table, "thead"), "tr");
  for (const label of [t("グラフ・版", "Graph and version"), t("接続元", "Source"),
    t("接続先", "Target"), t("入力番号", "Input slot"), t("通過回数", "Transfers")])
    el(head, "th", label).scope = "col";
  const body = el(table, "tbody");
  body.id = "transferRows";

  const size = 100;
  let data, request, start, cursor, timer, origin, elapsed;
  const graphName = graph => graph ? graph.id + " @" + graph.version : t("メイン", "Main");
  function draw(offset) {
    const rows = data?.counts || [];
    start = offset;
    const end = Math.min(rows.length, start + size);
    prev.disabled = !start;
    next.disabled = end === rows.length;
    page.textContent = rows.length ? (start + 1) + "–" + end + " / " + rows.length : "0 / 0";
    body.replaceChildren();
    for (let i = start; i < end; i++) {
      const edge = rows[i], row = el(body, "tr");
      for (const value of [graphName(edge.graph), edge.source, edge.target, edge.index + 1, edge.count])
        el(row, "td", String(value));
    }
    update();
  }
  function update() {
    const length = data?.events.length || 0;
    const playing = timer !== undefined;
    play.textContent = playing ? t("一時停止", "Pause") : t("再生", "Play");
    play.disabled = cursor >= length;
    step.disabled = playing || play.disabled;
    reset.disabled = !length;
    warning.hidden = !data?.incomplete;
    status.textContent = data ? data.run_id + " · " + cursor + " / " + length + " · " +
      (!length ? t("転送記録なし", "No recorded transfers") :
        playing ? t("再生中", "Playing") : cursor === length ? t("完了", "Finished") :
        cursor ? t("一時停止中", "Paused") : t("再生準備完了", "Ready")) : "";
    current.textContent = "";
    body.querySelector("[aria-current]")?.removeAttribute("aria-current");
    if (!cursor) return;
    const event = data.events[cursor - 1], edge = data.counts[event.edge];
    body.children[event.edge - start]?.setAttribute("aria-current", "true");
    current.textContent = graphName(edge.graph) + " · " + edge.source + " → " + edge.target +
      t(" · 入力 ", " · Input ") + (edge.index + 1) + t(" · フレーム ", " · Frame ") +
      event.frame + " · " + event.at_ns + " ns";
  }
  function rewind() {
    clearTimeout(timer);
    timer = undefined;
    elapsed = 0n;
    cursor = 0;
  }
  // Only the short local clock interval is converted from milliseconds.
  // Use absolute deadlines so late callbacks never accumulate drift.
  function position() {
    return elapsed + BigInt(Math.floor((performance.now() - origin) * 1e6));
  }
  function tick() {
    if (!dialog.open) return;
    const now = position(), events = data.events;
    while (cursor < events.length && BigInt(events[cursor].at_ns) <= now) cursor++;
    timer = undefined;
    if (cursor < events.length) {
      const ms = (BigInt(events[cursor].at_ns) - now + 999999n) / 1000000n;
      timer = setTimeout(tick, Number(ms > 2147483647n ? 2147483647n : ms));
    }
    update();
  }
  function toggle() {
    if (!dialog.open || composing || play.disabled) return;
    if (timer !== undefined) {
      elapsed = position();
      clearTimeout(timer);
      timer = undefined;
      update();
    } else {
      origin = performance.now();
      tick();
    }
  }
  async function loadTrace() {
    if (!dialog.open || composing) return;
    request?.abort();
    request = null;
    dialog.removeAttribute("aria-busy");
    rewind();
    data = null;
    draw(0);
    error.textContent = "";
    save.disabled = !snapshot || selected !== snapshot;
    sourceLabel.textContent = !selected ? "" : selected === snapshot ?
      t("開いた時点のデバッグ記録", "Debugger snapshot at open") :
      t("外部記録 · ", "Imported events · ") + selected.name;
    const rate = speed.valueAsNumber;
    if (!Number.isFinite(rate) || rate <= 0) {
      error.textContent = t("正の再生倍率を指定してください。", "Enter a positive playback speed.");
      return;
    }
    if (!selected) return;
    const active = request = new AbortController();
    const stale = () => !dialog.open || active !== request;
    dialog.setAttribute("aria-busy", "true");
    status.textContent = t("記録を読み込み中…", "Reading trace…");
    try {
      if (selected.size > 8388608) throw Error("> 8 MiB");
      const bytes = await selected.arrayBuffer();
      if (stale()) return;
      const result = await requestDocument(bytes, {transfers:String(rate)}, active.signal);
      if (stale()) return;
      data = result;
      draw(0);
    } catch (e) {
      if (stale()) return;
      data = null;
      draw(0);
      error.textContent = e.message;
    } finally {
      if (active === request) {
        request = null;
        dialog.removeAttribute("aria-busy");
      }
    }
  }
  file.onchange = () => {
    if (composing || !file.files.length) return;
    selected = file.files[0];
    file.value = "";
    loadTrace();
  };
  speed.oninput = e => { if (!e.isComposing) loadTrace(); };
  speed.addEventListener("compositionend", () => queueMicrotask(loadTrace));
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => {
    request?.abort();
    rewind();
    dialog.remove();
  };
  rewind();
  draw(0);
  dialog.showModal();
  if (snapshot) loadTrace();
}

"use strict";

function openSyncCapture() {
  if (composing || $("syncCaptureDialog")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "syncCaptureDialog";
  dialog.setAttribute("aria-labelledby", "syncCaptureTitle");
  const top = el(dialog, "div", undefined, "sync-row");
  el(top, "h2", t("出力と画像の同期", "Synchronized output and capture")).id = "syncCaptureTitle";
  button(top, t("閉じる", "Close"), () => { if (!composing) dialog.close(); }).id = "syncCaptureClose";
  el(dialog, "p", t("オフラインの模擬計測です。同じ世代の出力完了通知と画像が揃うと、結果を一度だけ確定します。",
    "Offline simulation. Each generation is committed once, when its output completion notice and image have both arrived."));
  const bar = el(dialog, "div", undefined, "sync-row");
  const label = el(bar, "label", t("計画例", "Example"));
  const preset = el(label, "select");
  preset.id = "syncCapturePreset";
  const examples = {
    paired: t("画像が先に到着", "Image arrives first"),
    timeout: t("出力の期限切れ", "Output timeout"),
    missing: t("画像が未着", "Missing image"),
    cancelled: t("途中で中止", "Cancellation"),
    retrigger: t("再トリガ", "Retrigger"),
  };
  for (const [id, name] of Object.entries(examples)) preset.add(new Option(name, id));
  const run = button(bar, t("模擬計測を実行", "Run simulation"), simulate, "primary");
  run.id = "syncCaptureRun";
  const plan = el(dialog, "textarea");
  plan.id = "syncCapturePlan";
  plan.setAttribute("aria-label", t("同期計画 JSON（512 KiB まで）", "Sync plan JSON (up to 512 KiB)"));
  plan.spellcheck = false;
  const status = el(dialog, "div");
  status.id = "syncCaptureStatus";
  status.setAttribute("role", "status");
  const error = el(dialog, "div", undefined, "error");
  error.id = "syncCaptureError";
  error.setAttribute("role", "alert");
  const output = el(dialog, "div");
  output.id = "syncCaptureOutput";
  let controller;

  function clear() {
    controller?.abort();
    controller = null;
    run.disabled = false;
    output.hidden = true;
    output.replaceChildren();
    error.textContent = status.textContent = "";
  }
  plan.oninput = clear;
  preset.onchange = () => {
    if (composing) return;
    clear();
    plan.value = syncPlans[preset.value];
  };
  preset.onchange();
  dialog.onkeydown = e => e.stopPropagation();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { clear(); dialog.remove(); };
  dialog.showModal();

  async function simulate() {
    if (composing || run.disabled) return;
    clear();
    run.disabled = true;
    status.textContent = t("模擬計測中…", "Simulating…");
    const active = controller = new AbortController();
    const current = () => dialog.open && controller === active;
    try {
      // Preserve integer frame numbers beyond JavaScript's safe range and duplicate keys.
      if (plan.value.length > 524288) throw Error("> 512 KiB");
      const input = new TextEncoder().encode(plan.value).buffer;
      if (input.byteLength > 524288) throw Error("> 512 KiB");
      const report = await requestDocument(input, {syncCapture: true}, active.signal);
      if (!current()) return;
      show(report);
      output.hidden = false;
    } catch (e) {
      if (!current()) return;
      clear();
      error.textContent = e.message;
    } finally {
      if (current()) run.disabled = false;
    }
  }

  function show(report) {
    const {commits, primary, related} = report;
    status.textContent = (commits.length
      ? t("出力と画像を確定", "Output and image committed") + " × " + commits.length
      : t("出力と画像の確定なし", "No output and image pairs committed")) +
      " · " + t("経過 ", "Elapsed ") + report.elapsed_ms + " ms";
    const metrics = el(output, "dl");
    function field(key, title, value, failed) {
      const cell = el(metrics, "div");
      el(cell, "dt", title);
      el(cell, "dd", value, failed ? "error" : "").id = "syncCapture" + key;
    }
    const fault = item => item.code + " · " + item.node;
    const none = t("なし", "None");
    const result = ok => ok ? t("成功", "Succeeded") : t("失敗", "Failed");
    field("Accepted", t("受付標本数 / ch", "Accepted / ch"), report.accepted);
    field("Generated", t("生成標本数 / ch", "Generated / ch"), report.generated);
    field("Starts", t("開始時刻 (ms)", "Starts (ms)"), report.starts_ms.join(", ") || "—");
    field("Ignored", t("無視した通知 / エッジ", "Ignored notices / edges"), report.ignored + " / " + report.ignored_edges);
    field("Primary", t("主因", "Primary fault"), primary ? fault(primary) : none, primary);
    field("Related", t("副因", "Related faults"), related.map(fault).join(", ") || none, related.length);
    field("Stopped", t("停止", "Stop"), result(report.stopped), !report.stopped);
    field("Released", t("解放", "Release"), result(report.released), !report.released);
    if (!commits.length) return;
    const table = el(output, "table");
    const heading = el(el(table, "thead"), "tr");
    for (const title of [t("世代", "Generation"), t("画像 / 完了 / 確定 (ms)", "Image / done / commit (ms)"), t("画像連番", "Frame number"),
      t("連番状態 / 欠番数", "Sequence / missing"),
      t("ピクセル", "Pixels") + " (" + report.width + " × " + report.height + ")", t("出力標本", "Output samples")])
      el(heading, "th", title).scope = "col";
    const rows = el(table, "tbody");
    rows.id = "syncCaptureResults";
    const states = {
      first: t("初回", "First"), consecutive: t("連続", "Consecutive"), gap: t("欠番", "Gap"),
      duplicate: t("重複", "Duplicate"), out_of_order: t("逆順", "Out of order"),
    };
    for (const item of commits) {
      const row = el(rows, "tr");
      const times = [item.image_ms, item.done_ms, item.ms].join(" / ");
      const state = states[item.sequence.status] ?? item.sequence.status;
      for (const value of [item.generation, times, item.number, state + " / " + item.sequence.missing])
        el(row, "td", value);
      for (const values of [item.pixels, item.rows]) {
        const cell = el(row, "td");
        if (values.length > 64)
          el(cell, "small", t("先頭 64 / 全 ", "First 64 of ") + values.length);
        el(cell, "div", JSON.stringify(values.slice(0, 64)));
      }
    }
  }
}

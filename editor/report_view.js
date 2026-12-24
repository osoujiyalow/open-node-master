// PERF-009. Report timing observations without invoking graph nodes.
function openReportView() {
  if (composing || $("reportDialog") || document.querySelector("dialog[open]")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "reportDialog";
  dialog.setAttribute("aria-labelledby", "reportTitle");
  const header = el(dialog, "div", undefined, "reportHeader");
  el(header, "h2", t("実行別レポート", "Run reports")).id = "reportTitle";
  button(header, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "reportClose";
  const file = el(el(dialog, "label", t("計測記録と試験結果（JSON · 1 MiB 以内）",
    "Measurements and test results (JSON · up to 1 MiB)")), "input");
  file.id = "reportFile";
  file.type = "file";
  file.accept = ".json,application/json";
  const profile = latestRunProfile();
  const snapshot = profile instanceof File ? profile : null;
  let selectedFile;
  const tools = el(dialog, "div", undefined, "reportHeader");
  const restore = button(tools, t("直前の実行に戻る", "Last run"), () => {
    if (!dialog.open || composing || !snapshot) return;
    loadReport(snapshot);
  });
  restore.id = "reportRestore";
  restore.disabled = !snapshot;
  const save = button(tools, t("計測記録を保存", "Save profile"), async () => {
    if (!dialog.open || composing || !snapshot || save.disabled) return;
    const bytes = await snapshot.arrayBuffer();
    if (dialog.open && selectedFile === snapshot && !save.disabled) downloadBytes(bytes, snapshot.name);
  });
  save.id = "reportSave";
  save.disabled = true;
  if (profile?.error) el(dialog, "p", profile.error);
  const timingNote = el(dialog, "p", t(
    "直前の実行の所要時間です。親の時間には子の処理も含みます。実行IDはこのページ内の連番です。保存ファイルには実行経路のIDが残ります。",
    "Latest run timings include child work in parent durations. Run IDs are local to this page. Saved profiles contain execution path IDs."));
  timingNote.hidden = true;
  const status = el(dialog, "p");
  status.id = "reportStatus";
  status.setAttribute("role", "status");
  const summary = el(dialog, "div", undefined, "reportSummary");
  const pick = el(el(summary, "label", t("実行 ID", "Run ID")), "select");
  pick.id = "reportRun";
  const exactId = el(summary, "code");
  const verdict = el(summary, "strong");
  verdict.id = "reportVerdict";
  verdict.setAttribute("role", "status");

  const state = passed => passed == null ? "untested" : passed ? "pass" : "fail";
  const outcome = passed => passed == null ? t("試験なし", "No tests")
    : passed ? t("合格", "Pass") : t("不合格", "Fail");
  function section(id, caption, labels, cells) {
    const container = el(dialog, "div", undefined, "reportSection");
    const bar = el(container, "div", undefined, "reportPager");
    el(bar, "h3", caption).id = id + "Title";
    const previous = button(bar, t("前へ", "Previous"), () => { if (!composing) draw(start - size); });
    previous.id = id + "Prev";
    const range = el(bar, "span");
    range.setAttribute("aria-live", "polite");
    const next = button(bar, t("次へ", "Next"), () => { if (!composing) draw(start + size); });
    next.id = id + "Next";
    const view = el(container, "div", undefined, "reportTable");
    const table = el(view, "table");
    table.setAttribute("aria-labelledby", id + "Title");
    const top = el(el(table, "thead"), "tr");
    for (const label of labels) el(top, "th", label).scope = "col";
    const body = el(table, "tbody");
    body.id = id;
    const size = 100;
    let rows, start;
    function draw(offset) {
      if (!dialog.open || offset < 0 || offset >= rows.length) return;
      start = offset;
      const end = Math.min(rows.length, start + size);
      range.textContent = (start + 1) + "–" + end + " / " + rows.length;
      previous.disabled = !start;
      next.disabled = end === rows.length;
      body.replaceChildren();
      for (const item of rows.slice(start, end)) {
        const row = el(body, "tr");
        if (Object.hasOwn(item, "passed")) row.dataset.state = state(item.passed);
        for (const value of cells(item)) el(row, "td", value == null ? "—" : String(value));
      }
      view.scrollTop = 0;
    }
    return items => {
      rows = items;
      container.hidden = rows === null;
      body.replaceChildren();
      view.hidden = !rows?.length;
      previous.disabled = next.disabled = true;
      previous.hidden = next.hidden = !(rows?.length > size);
      range.textContent = t("記録なし", "No records");
      if (rows?.length) draw(0);
    };
  }
  const measurements = section("reportMeasurements", t("計測", "Measurements"),
    [t("項目", "Metric"), t("単位", "Unit"), t("有効", "Valid"), t("欠測", "Missing"), t("平均", "Mean")],
    m => [m.metric, m.unit, m.valid, m.missing, m.mean]);
  const tests = section("reportTests", t("試験", "Tests"),
    [t("試験名", "Test name"), t("判定", "Result")], test => [test.name, outcome(test.passed)]);
  const note = el(dialog, "p", t("平均は有効な標本のみで計算します。有効な標本がない場合は — で示します。",
    "Means exclude missing samples. A dash (—) means no valid samples."));
  let runs, request, current;
  function show(index) {
    const run = runs[index];
    current = index;
    exactId.textContent = run?.run_id ?? "";
    summary.hidden = note.hidden = !run;
    pick.disabled = !run;
    verdict.textContent = run ? outcome(run.passed) : "";
    if (run) verdict.dataset.state = state(run.passed);
    else delete verdict.dataset.state;
    measurements(run?.measurements ?? null);
    tests(run?.tests ?? null);
  }
  function report(kind, text) {
    status.dataset.state = kind;
    status.textContent = text;
  }
  function clear() {
    runs = [];
    pick.replaceChildren();
    show(-1);
  }
  pick.onchange = () => {
    if (!dialog.open || composing || !runs[pick.selectedIndex]) {
      pick.selectedIndex = current;
      return;
    }
    show(pick.selectedIndex);
  };
  file.onchange = () => {
    const selected = file.files[0];
    file.value = "";
    if (selected && dialog.open && !composing) loadReport(selected);
  };
  async function loadReport(selected) {
    selectedFile = selected;
    save.disabled = true;
    timingNote.hidden = selected !== snapshot;
    request?.abort();
    const active = request = new AbortController();
    const stale = () => !dialog.open || active !== request;
    clear();
    const prefix = selected.name + " · ";
    report("busy", prefix + t("集計中…", "Summarizing…"));
    try {
      if (selected.size > 1048576) throw Error("> 1 MiB");
      const bytes = await selected.arrayBuffer();
      if (stale()) return;
      const data = await requestDocument(bytes, {runReport:true}, active.signal);
      if (stale()) return;
      if (!Array.isArray(data)) throw Error(t("レポート形式が不正です。", "Invalid report."));
      if (!data.length) {
        report("empty", prefix + t("実行記録なし", "No runs"));
        return;
      }
      runs = data;
      const options = document.createDocumentFragment();
      for (const [i,run] of runs.entries()) options.append(new Option((i + 1) + ". " + run.run_id, run.run_id));
      pick.append(options);
      pick.selectedIndex = 0;
      show(0);
      save.disabled = selected !== snapshot;
      report("ready", prefix + runs.length + t(" 件の実行", runs.length === 1 ? " run" : " runs"));
    } catch (error) {
      if (stale()) return;
      clear();
      report("error", prefix + error.message);
    } finally {
      if (active === request) request = null;
    }
  }
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => {
    request?.abort();
    dialog.remove();
  };
  clear();
  report("idle", t("集計するファイルを選択してください。", "Choose a file to summarize."));
  dialog.showModal();
  if (snapshot) loadReport(snapshot);
}

// Export timing observations only. Count the compact UTF-8 representation
// as samples arrive, keeping ambiguous display paths separate by trace position.
function latestRunProfile() {
  if (job || dbg.worker || !Array.isArray(result?.trace)) return null;
  const runId = mirrorSessions.get(result);
  if (!runId) return null;
  const limit = 1048576;
  const tooLarge = () => ({error:t("実行記録がレポートの上限（1 MiB）を超えています。",
    "The run profile exceeds the 1 MiB report limit.")});
  const report = {profiles:[], tests:[]};
  const paths = new Set(), encoder = new TextEncoder();
  let bytes = JSON.stringify(report).length; // ASCII envelope, including brackets.
  function add(metric) {
    const profile = {run_id:runId, metric, unit:"ns", samples:[]};
    bytes += encoder.encode(JSON.stringify(profile)).byteLength + (report.profiles.length ? 1 : 0);
    report.profiles.push(profile);
    return profile.samples;
  }
  function append(samples, ns) {
    const value = Number.isSafeInteger(ns) && ns >= 0 ? ns : null;
    bytes += String(value).length + (samples.length ? 1 : 0);
    samples.push(value);
  }
  if (runId.length > limit || result.trace.length > limit / 2) return tooLarge();
  append(add("run"), result.ns);
  if (bytes > limit) return tooLarge();
  for (const [index, {id, ns}] of result.trace.entries()) {
    if (typeof id !== "string") return null;
    if (id.length + runId.length > limit - bytes) return tooLarge();
    // A user-chosen local ID may be identical to a rendered child path.
    // Retain every event separately, including repeats at the same level.
    const metric = paths.has(id) ? "step " + (index + 1) + " path " + id : "path " + id;
    paths.add(id);
    append(add(metric), ns);
    if (bytes > limit) return tooLarge();
  }
  return new File([JSON.stringify(report)], "run-profile.json", {type:"application/json"});
}

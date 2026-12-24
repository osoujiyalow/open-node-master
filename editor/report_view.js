// PERF-009. Inspect one report file at a time without loading a graph.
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
  file.onchange = async () => {
    const selected = file.files[0];
    file.value = "";
    if (!selected || !dialog.open || composing) return;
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
      report("ready", prefix + runs.length + t(" 件の実行", runs.length === 1 ? " run" : " runs"));
    } catch (error) {
      if (stale()) return;
      clear();
      report("error", prefix + error.message);
    } finally {
      if (active === request) request = null;
    }
  };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => {
    request?.abort();
    dialog.remove();
  };
  clear();
  report("idle", t("集計するファイルを選択してください。", "Choose a file to summarize."));
  dialog.showModal();
}

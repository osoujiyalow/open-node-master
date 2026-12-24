// PERF-008. Compare numeric sequences in isolation from the open document.
function openRegression() {
  if (composing || $("regressionDialog") || document.querySelector("dialog[open]")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "regressionDialog";
  dialog.setAttribute("aria-labelledby", "regressionTitle");
  const header = el(dialog, "div", undefined, "regressionHeader");
  el(header, "h2", t("回帰比較", "Regression comparison")).id = "regressionTitle";
  button(header, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "regressionClose";
  el(dialog, "p", t("合格条件　|実測値 − 基準値| ≤ 絶対許容差 ＋ 相対許容差 × |基準値|",
    "Pass when |measured − reference| ≤ absolute + relative × |reference|"));
  const upload = el(dialog, "fieldset");
  el(upload, "legend", t("ファイルで比較", "Compare a file"));
  const file = el(el(upload, "label", t("JSON を選ぶと自動で比較します。手入力欄は使いません。",
    "Choosing a JSON file compares it immediately, ignoring manual fields.")), "input");
  file.type = "file";
  file.id = "regressionFile";
  file.accept = ".json,application/json";
  el(upload, "small", t("例　examples/regression.json　·　1 MiB 以内、各配列 50,000 件以内",
    "Example · examples/regression.json · 1 MiB maximum, up to 50,000 values per array"));
  const manual = el(dialog, "fieldset");
  el(manual, "legend", t("手入力で比較", "Compare manual entries"));
  const grid = el(manual, "div", undefined, "regressionGrid");
  function field(id, title, placeholder) {
    const label = el(grid, "label", title);
    const input = el(label, placeholder ? "textarea" : "input");
    input.id = "regression" + id;
    if (placeholder) {
      input.rows = 2;
      input.spellcheck = false;
      input.placeholder = placeholder;
    } else {
      input.type = "number";
      input.min = "0";
      input.step = "any";
      input.value = "0";
    }
    return input;
  }
  const reference = field("Reference", t("基準値（JSON 配列）", "Reference (JSON array)"), "[100, 100, 0]");
  const measured = field("Measured", t("実測値（JSON 配列）", "Measured (JSON array)"), "[102, 103, 1]");
  const absolute = field("Absolute", t("絶対許容差", "Absolute tolerance"));
  const relative = field("Relative", t("相対許容差", "Relative tolerance"));
  addRegressionOutput(manual, reference, measured, clear);
  button(manual, t("手入力の値を比較", "Compare manual values"), () => compare(null), "primary").id = "regressionCompare";
  const status = el(dialog, "p");
  status.id = "regressionStatus";
  status.setAttribute("role", "status");
  const pager = el(dialog, "div", undefined, "regressionPager");
  const prev = button(pager, t("前へ", "Previous"), () => draw(start - size));
  prev.id = "regressionPrev";
  const range = el(pager, "span");
  range.setAttribute("aria-live", "polite");
  const next = button(pager, t("次へ", "Next"), () => draw(start + size));
  next.id = "regressionNext";
  const viewport = el(dialog, "div", undefined, "regressionResults");
  const table = el(viewport, "table");
  const head = el(el(table, "thead"), "tr");
  for (const label of [t("位置（0始まり）", "Index (from 0)"), t("基準値", "Reference"),
    t("実測値", "Measured"), t("不合格の理由", "Failure reason")])
    el(head, "th", label).scope = "col";
  const body = el(table, "tbody");
  body.id = "regressionRows";
  const reasons = {
    missing_reference:t("基準値なし", "Missing reference"),
    missing_measurement:t("実測値なし", "Missing measurement"),
    non_finite:t("非有限値", "Non-finite value"),
    tolerance:t("許容差超過", "Outside tolerance"),
  };
  const size = 100, limit = 1048576;
  let request, differences, start;
  function report(state, text) {
    status.dataset.state = state;
    status.textContent = text;
  }
  function clear() {
    request?.abort();
    request = null;
    differences = [];
    start = 0;
    body.replaceChildren();
    prev.disabled = next.disabled = true;
    pager.hidden = viewport.hidden = true;
    report("idle", "");
  }
  function draw(offset) {
    if (!dialog.open || composing || offset < 0 || offset >= differences.length) return;
    start = offset;
    const end = Math.min(start + size, differences.length);
    prev.disabled = !start;
    next.disabled = end === differences.length;
    range.textContent = (start + 1) + "–" + end + " / " + differences.length;
    body.replaceChildren();
    for (const d of differences.slice(start, end)) {
      const row = el(body, "tr");
      row.dataset.reason = d.reason;
      for (const value of [d.index, d.reference, d.measured, reasons[d.reason]])
        el(row, "td", value == null ? "—" : String(value));
    }
    pager.hidden = viewport.hidden = false;
    viewport.scrollTop = 0;
  }
  function manualBytes() {
    const a = absolute.valueAsNumber, r = relative.valueAsNumber;
    if (![absolute, relative].every(field => Number.isFinite(field.valueAsNumber) && field.valueAsNumber >= 0 &&
        (field.valueAsNumber !== 0 || !/[1-9]/.test(field.value.split(/[eE]/)[0]))))
      throw Error(t("許容差は0以上の有限値で指定してください。", "Enter finite, nonnegative tolerances."));
    const x = reference.value, y = measured.value;
    if (x.length + y.length > limit) throw Error("> 1 MiB");
    // Require a single array per field, but let Rust read the original numeric
    // literals. Reserializing the parsed arrays could replace overflow by null.
    function array(text) {
      try { return Array.isArray(JSON.parse(text)); } catch { return false; }
    }
    if (!array(x) || !array(y))
      throw Error(t("基準値と実測値に JSON 配列を入力してください。", "Enter JSON arrays for both sequences."));
    return new TextEncoder().encode('{"reference":' + x + ',"measured":' + y +
      ',"absolute":' + a + ',"relative":' + r + '}');
  }
  async function compare(selected) {
    if (!dialog.open || composing) return;
    clear();
    const active = request = new AbortController();
    const stale = () => !dialog.open || request !== active;
    const source = (selected ? selected.name : t("手入力", "Manual")) + " · ";
    report("busy", source + t("比較中…", "Comparing…"));
    try {
      if (selected && selected.size > limit) throw Error("> 1 MiB");
      const bytes = selected ? new Uint8Array(await selected.arrayBuffer()) : manualBytes();
      if (stale()) return;
      if (bytes.byteLength > limit) throw Error("> 1 MiB");
      const result = await compareRegression(bytes, active.signal);
      if (stale()) return;
      differences = result.differences;
      if (result.passed) report("pass", source + t("合格", "Pass"));
      else {
        report("fail", source + t("不合格 · 差分 ", "Fail · Differences ") + differences.length);
        draw(0);
      }
    } catch (error) {
      if (!stale()) report("error", source + t("エラー · ", "Error · ") + error.message);
    } finally {
      if (active === request) request = null;
    }
  }
  manual.oninput = clear;
  manual.addEventListener("compositionstart", clear);
  file.onchange = () => {
    const selected = file.files[0];
    file.value = "";
    if (selected) compare(selected);
  };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { clear(); dialog.remove(); };
  clear();
  dialog.showModal();
}

function compareRegression(bytes, signal) {
  return requestDocument(bytes, {regression:true}, signal);
}

// Copy only numeric output data already present in the last run.
function addRegressionOutput(manual, reference, measured, clear) {
  const run = result, outputs = run?.outputs;
  if (!outputs || job || dbg.worker || composing) return;
  function numeric(value) {
    if (Number.isFinite(value)) return true;
    if (!Array.isArray(value) || value.length > 50000) return false;
    for (const sample of value) if (!Number.isFinite(sample)) return false;
    return true;
  }
  const entries = Object.entries(outputs).filter(([, value]) => numeric(value));
  if (!entries.length) return;
  const row = el(manual, "div", undefined, "regressionOutputTools");
  const label = el(row, "label", t("前回の実行結果", "Last run output"));
  const pick = el(label, "select");
  pick.id = "regressionOutput";
  pick.oninput = e => e.stopPropagation();
  for (const [id, value] of entries) {
    const count = Array.isArray(value) ? value.length : 1;
    pick.add(new Option((pick.length + 1) + ". " + id + " · " + count + t(" 件", count === 1 ? " sample" : " samples"), id));
  }
  const notice = el(row, "small");
  notice.setAttribute("role", "status");
  notice.id = "regressionOutputNotice";
  const exact = el(label, "code", pick.value);
  pick.onchange = () => { notice.textContent = ""; exact.textContent = pick.value; };
  function copy(field) {
    if (composing || job || dbg.worker || run !== result || run.outputs !== outputs ||
        !manual.closest("dialog")?.open || !manual.isConnected) return;
    const choice = entries[pick.selectedIndex];
    if (!choice) return;
    const [id, value] = choice;
    if (pick.value !== id || !Object.is(outputs[id], value) || !numeric(value)) return;
    const text = str(Array.isArray(value) ? value : [value]);
    // Numeric arrays serialize to ASCII. Include the smallest possible
    // request envelope so an unusable output never overwrites manual work.
    const envelope = str({reference:[],measured:[],absolute:0,relative:0}).length - 2;
    if (text.length + envelope > 1048576) {
      notice.textContent = t("この出力だけで比較用データが 1 MiB を超えます。", "This output alone exceeds the 1 MiB request limit.");
      return;
    }
    notice.textContent = "";
    field.value = text;
    clear();
  }
  button(row, t("基準値にコピー", "Copy to reference"), () => copy(reference)).id = "regressionUseReference";
  button(row, t("実測値にコピー", "Copy to measured"), () => copy(measured)).id = "regressionUseMeasured";
}

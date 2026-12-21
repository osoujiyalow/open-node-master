"use strict";

// Detached from the project: CSV parsing, numeric conversion, averaging and
// display rounding all belong to the same Rust implementation as the CLI.
function openMeasurement() {
  if (composing || $("measurementDialog")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "measurementDialog";
  dialog.setAttribute("aria-labelledby", "measurementTitle");
  const heading = el(dialog, "div", undefined, "measurement-row");
  el(heading, "h2", t("CSV 列の平均", "CSV column mean")).id = "measurementTitle";
  const close = button(heading, "×", () => { if (!composing) dialog.close(); });
  close.id = "measurementClose";
  close.setAttribute("aria-label", t("閉じる", "Close"));
  el(dialog, "p", t(
    "見出しなしの UTF-8 CSV を使用します。1表では指定列の平均を、行数と列数が同じ複数表では同じ行・列のファイル間平均を求めます。丸めるのは表示値だけです。",
    "Use UTF-8 CSV without headers. One file gives the column mean. Multiple files of the same shape give one mean per row across files for that column. Only the display value is rounded.",
  ));
  function control(parent, id, caption, tag) {
    const label = el(parent, "label", caption);
    const field = el(label, tag);
    field.id = "measurement" + id;
    return field;
  }
  const source = control(dialog, "Source", t("入力方法", "Source"), "select");
  source.add(new Option(t("テキスト", "Text"), "text"));
  source.add(new Option(t("ファイル（複数可）", "One or more files"), "files"));
  const csv = control(dialog, "Text", "CSV", "textarea");
  csv.rows = 5;
  csv.spellcheck = false;
  csv.value = "0,1.25\n1,2.50";
  const files = control(dialog, "Files", t("CSV ファイル", "CSV files"), "input");
  files.type = "file";
  files.multiple = true;
  files.accept = ".csv,text/csv";
  files.parentElement.hidden = true;
  el(dialog, "small", t(
    "最大256表・合計20万セル、送信データは 8 MiB まで。",
    "Up to 256 tables, 200,000 cells total and 8 MiB per request.",
  ));
  const settings = el(dialog, "div", undefined, "measurement-row");
  const column = control(settings, "Column", t("列番号（0から）", "Column (zero-based)"), "input");
  const digits = control(settings, "Digits", t("表示する小数桁数", "Decimal places"), "input");
  for (const field of [column, digits]) {
    field.type = "number";
    field.required = true;
    field.min = 0;
    field.step = 1;
  }
  column.value = 1;
  digits.max = 15;
  digits.value = 2;
  const run = button(settings, t("平均を求める", "Calculate mean"), calculate, "primary");
  run.id = "measurementRun";
  const status = el(dialog, "div");
  status.id = "measurementStatus";
  status.setAttribute("role", "status");
  const error = el(dialog, "div");
  error.id = "measurementError";
  error.setAttribute("role", "alert");
  const table = el(dialog, "table");
  table.id = "measurementTable";
  const head = el(el(table, "thead"), "tr");
  for (const title of [t("入力", "Source"), t("平均値（未丸め）", "Mean (unrounded)"), t("表示値", "Display")])
    el(head, "th", title).scope = "col";
  const results = el(table, "tbody");
  results.id = "measurementResults";

  const pager = el(dialog, "div", undefined, "measurement-row");
  pager.id = "measurementPages";
  const previous = button(pager, t("前へ", "Previous"), () => showPage(offset - 100));
  previous.id = "measurementPrevious";
  const range = el(pager, "span");
  const next = button(pager, t("次へ", "Next"), () => showPage(offset + 100));
  next.id = "measurementNext";
  let controller;
  let revision = 0, lastDigits = digits.value, report, offset;
  function showPage(start) {
    if (composing || !report || start < 0 || start >= report.values.length) return;
    const { values, display, names } = report;
    offset = start;
    const end = Math.min(start + 100, values.length);
    results.replaceChildren();
    head.firstElementChild.textContent = names.length === 1
      ? t("入力", "Source") : t("行番号（1から）", "Row (one-based)");
    for (let i = start; i < end; i++) {
      const row = el(results, "tr");
      el(row, "td", names.length === 1 ? names[0] : i + 1);
      el(row, "td", values[i]);
      el(row, "td", display[i]);
    }
    previous.disabled = start === 0;
    next.disabled = end === values.length;
    range.textContent = (start + 1) + "–" + end + " / " + values.length;
    pager.hidden = values.length <= 100;
    table.hidden = false;
  }
  function invalidate() {
    revision++;
    controller?.abort();
    controller = null;
    results.replaceChildren();
    table.hidden = pager.hidden = true;
    report = null;
    error.textContent = status.textContent = "";
    run.disabled = false;
    const useFiles = source.value === "files";
    files.parentElement.hidden = !useFiles;
    csv.parentElement.hidden = useFiles;
  }
  dialog.oninput = invalidate;
  source.onchange = files.onchange = invalidate;
  dialog.onkeydown = event => event.stopPropagation();
  dialog.oncancel = event => { if (composing) event.preventDefault(); };
  dialog.onclose = () => {
    revision++;
    controller?.abort();
    controller = null;
    dialog.remove();
  };
  invalidate();
  dialog.showModal();

  async function calculate() {
    if (composing || run.disabled) return;
    invalidate();
    const ticket = revision;
    const current = () => ticket === revision && dialog.open;
    try {
      if (!digits.checkValidity() || !Number.isInteger(digits.valueAsNumber)) {
        digits.value = lastDigits;
        throw Error(t("小数桁数は0～15の整数です。前の設定に戻しました。",
          "Use 0–15 decimal places. The previous setting was restored."));
      }
      lastDigits = digits.value;
      if (!column.checkValidity() || !Number.isSafeInteger(column.valueAsNumber))
        throw Error(t("列番号は0以上の整数を入力してください。", "Use an integer column of 0 or more."));
      run.disabled = true;
      status.textContent = t("計算中…", "Calculating…");
      const names = [], tables = [];
      if (source.value === "files") {
        const selection = [...files.files];
        if (!selection.length || selection.length > 256)
          throw Error(t("1～256 個のファイルを選択してください。", "Select 1–256 files."));
        if (selection.reduce((bytes, file) => bytes + file.size, 0) > 8388608)
          throw Error("> 8 MiB");
        const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
        for (const file of selection) {
          const bytes = await file.arrayBuffer();
          if (!current()) return;
          try {
            tables.push(decoder.decode(bytes));
          } catch {
            throw Error(file.name + t(" は正しい UTF-8 ではありません。", " is not valid UTF-8."));
          }
          names.push(file.name);
        }
      } else {
        if (csv.value.length > 8388608) throw Error("> 8 MiB");
        names.push(t("テキスト", "Text"));
        tables.push(csv.value);
      }
      const input = new TextEncoder().encode(str({
        tables, column: column.valueAsNumber, digits: digits.valueAsNumber,
      })).buffer;
      if (input.byteLength > 8388608) throw Error("> 8 MiB");
      controller = new AbortController();
      const { values, display } = await requestDocument(input, { measurement: true }, controller.signal);
      if (!current()) return;
      if (!values.length || values.length !== display.length || (names.length === 1 && values.length !== 1))
        throw Error(t("結果の件数が一致しません。", "Unexpected result count."));
      report = { values, display, names };
      showPage(0);
      status.textContent = names.length === 1 ? t("計算完了", "Calculation complete")
        : names.length + t(" 表の行別平均 · ", " files averaged · ") + values.length + t(" 行", " rows");
    } catch (e) {
      if (!current()) return;
      invalidate();
      error.textContent = e.message;
    } finally {
      if (current()) run.disabled = false;
    }
  }
}

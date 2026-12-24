// Preferences belong to the output node. The source tensor remains untouched.
const tablePreferences = new WeakMap();
function addTableButton(card, node, value, caption) {
  const open = button(card.querySelector(".dash-name"), t("表を表示", "Table"), () => {
    if (composing || !open.isConnected || $("tableDialog")) return;
    const dialog = el(document.body, "dialog");
    dialog.id = "tableDialog";
    dialog.setAttribute("aria-labelledby", "tableTitle");
    dialog.onclose = () => dialog.remove();
    dialog.oncancel = e => { if (composing) e.preventDefault(); };
    const bar = el(dialog, "div", undefined, "tableBar");
    el(bar, "h2", caption).id = "tableTitle";
    button(bar, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
    const prefs = tablePreferences.get(node);
    const saved = prefs?.shape === value.shape[1] && prefs.type === value.data?.dtype ? prefs : null;
    const settings = el(dialog, "div", undefined, "tableConfig");
    function option(id, name, initial, hint) {
      const label = el(settings, "label", name);
      const input = el(label, "textarea");
      input.id = id;
      input.rows = 2;
      input.spellcheck = false;
      input.placeholder = hint;
      input.value = initial ?? "";
      return input;
    }
    const names = option("tableNames", t("列名", "Column names"), saved?.names, t('["時刻", "電圧"]', '["Time", "Voltage"]'));
    const digits = option("tableFormats", t("小数桁数", "Decimal places"), saved?.digits, "[1, 3]");
    const apply = button(settings, t("表示に適用", "Apply view"), update, "primary");
    apply.id = "tableApply";
    el(dialog, "p", t("列数分の JSON 配列を入力します。空欄は自動設定です。小数桁数は 0〜15、指定しない列は null です。",
      "Use one JSON entry per column or leave blank for defaults. Use 0–15 decimal places or null for automatic formatting."));
    const error = el(dialog, "div");
    error.id = "tableError";
    error.setAttribute("role", "alert");
    const scroller = el(dialog, "div", undefined, "tableScroll");
    scroller.tabIndex = 0;
    const table = el(scroller, "table");
    table.id = "tableGrid";
    table.setAttribute("aria-labelledby", "tableTitle");
    const pages = el(dialog, "div", undefined, "tableBar");
    let model, row = 0, col = 0;
    const height = 50, width = 12;
    function pager(ja, en, delta, vertical) {
      return button(pages, t(ja,en), event => {
        try {
          if (vertical) row += delta;
          else col += delta;
          draw();
          if (event.currentTarget.disabled) {
            const opposite = vertical ? (delta > 0 ? prevRows : nextRows) :
              (delta > 0 ? prevCols : nextCols);
            opposite.focus();
          }
        } catch (e) {
          if (vertical) row -= delta;
          else col -= delta;
          error.textContent = e.message;
        }
      });
    }
    const prevRows = pager("前の行","Previous rows",-height,true);
    const prevCols = pager("前の列","Previous columns",-width,false);
    const info = el(pages, "span");
    info.setAttribute("aria-live", "polite");
    const nextCols = pager("次の列","Next columns",width,false);
    const nextRows = pager("次の行","Next rows",height,true);
    function draw() {
      const endRow = Math.min(row + height, model.rows), endCol = Math.min(col + width, model.cols);
      const head = document.createElement("thead"), body = document.createElement("tbody");
      const header = el(head,"tr");
      for (let c = col; c < endCol; c++) el(header,"th",model.header(c)).scope = "col";
      for (let r = row; r < endRow; r++) {
        const tr = el(body,"tr");
        for (let c = col; c < endCol; c++) el(tr,"td",model.cell(r,c));
      }
      table.replaceChildren(head,body);
      scroller.scrollTop = scroller.scrollLeft = 0;
      prevRows.disabled = row === 0;
      nextRows.disabled = endRow === model.rows;
      prevCols.disabled = col === 0;
      nextCols.disabled = endCol === model.cols;
      prevRows.hidden = nextRows.hidden = model.rows <= height;
      prevCols.hidden = nextCols.hidden = model.cols <= width;
      const range = (start,end,total) => total ? (start+1) + "–" + end + " / " + total : "0";
      info.textContent = t("行 ", "Rows ") + range(row,endRow,model.rows) + t(" · 列 ", " · Columns ") + range(col,endCol,model.cols);
    }
    function parseSetting(input) {
      if (!input.value.trim()) return null;
      try {
        if (input.value.length <= 1_048_576) {
          const values = JSON.parse(input.value);
          if (Array.isArray(values)) return values;
        }
      } catch { /* Use a localized diagnostic. */ }
      throw Error(t("列設定は長さ 1,048,576 以内の JSON 配列で指定してください。",
        "Enter column settings as a JSON array up to 1,048,576 code units long."));
    }
    function update() {
      if (composing) return;
      const old = {model,row,col};
      try {
        model = dashboardTable(value,parseSetting(names),parseSetting(digits));
        row = col = 0;
        draw();
        error.textContent = "";
        tablePreferences.set(node, {shape:value.shape[1],type:value.data?.dtype,names:names.value,digits:digits.value});
      } catch (e) {
        ({model,row,col} = old);
        error.textContent = e.message;
      }
    }
    update();
    dialog.showModal();
  }, "tableOpen");
  open.setAttribute("aria-haspopup", "dialog");
}
// UI-010. Keep the row-major tensor intact. Compute only requested labels
// and cells, even when an empty dimension leaves a very large other axis.
function dashboardTable(value, names = null, formats = null) {
  const badShape = () => Error(t("2次元の形状と要素数を確認してください。",
    "Check the two-dimensional shape and element count."));
  const badType = () => Error(t("数値または真偽値の表を指定してください。",
    "Expected a numeric or boolean table."));
  const invalidIndex = () => Error(t("行または列が範囲外です。", "Row or column is out of range."));
  const shape = value?.shape;
  if (!Array.isArray(shape) || shape.length !== 2) throw badShape();
  function axis(text) {
    if (typeof text !== "string" || !/^\d+$/.test(text)) throw badShape();
    const length = Number(text);
    if (!Number.isSafeInteger(length))
      throw Error(t("表の軸の長さが安全な整数範囲を超えています。",
        "Table dimension exceeds the safe integer range."));
    return length;
  }
  const rows = axis(shape[0]), cols = axis(shape[1]);
  const numeric = Object.hasOwn(value, "data");
  if (numeric === Object.hasOwn(value, "values")) throw badType();
  const dtype = value.data?.dtype;
  if (numeric && !numericKinds.includes(dtype)) throw badType();
  const values = numeric ? value.data.values : value.values;
  if (!Array.isArray(values) || values.length !== rows * cols || values.length > 1000000)
    throw badShape();
  const type = numeric ? "string" : "boolean";
  for (let i = 0; i < values.length; i++)
    if (typeof values[i] !== type) throw badType();

  if (names !== null) {
    if (!Array.isArray(names) || names.length !== cols)
      throw Error(t("列名の数が列数と一致しません。", "Column name count does not match the column count."));
    for (let c = 0; c < cols; c++)
      if (typeof names[c] !== "string")
        throw Error(t("列名は文字列で指定してください。", "Column names must be strings."));
  }
  if (formats !== null) {
    if (!Array.isArray(formats) || formats.length !== cols)
      throw Error(t("書式の数が列数と一致しません。", "Format count does not match the column count."));
    for (let c = 0; c < cols; c++) {
      const digits = formats[c];
      if (digits === null) continue;
      if (!numeric)
        throw Error(t("真偽値には小数桁を指定できません。", "Boolean cells cannot use decimal places."));
      if (!Number.isInteger(digits) || digits < 0 || digits > 15)
        throw Error(t("小数桁数は0～15の整数で指定してください。",
          "Use an integer from 0 to 15 for decimal places."));
    }
  }
  function checkColumn(c) {
    if (!Number.isInteger(c) || c < 0 || c >= cols) throw invalidIndex();
  }
  function header(c) {
    checkColumn(c);
    return names === null ? "C" + (c + 1) : names[c];
  }
  function cell(r, c) {
    checkColumn(c);
    if (!Number.isInteger(r) || r < 0 || r >= rows) throw invalidIndex();
    const raw = values[r * cols + c];
    if (!numeric) return String(raw);
    const digits = formats?.[c];
    if (digits == null) return raw;
    const text = numericLiteral(dtype, raw).value;
    if (dtype === "f32" || dtype === "f64") {
      const number = Number(text);
      return displayDigits(dtype === "f32" ? Math.fround(number) : number, digits);
    }
    // Integer text must not pass through a binary64 approximation.
    return String(BigInt(text)) + (digits ? "." + "0".repeat(digits) : "");
  }
  return {rows, cols, header, cell};
}

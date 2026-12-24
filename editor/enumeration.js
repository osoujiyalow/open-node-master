"use strict";

// Every binding uses the persistent item ID. A localized caption is never a key.
function enumStarter(k) {
  if (k === "enum_case")
    return { enum_case: { type_id: "mode", arms: { 0: 0, 2: 42 }, default: 0 } };
  return { enum_select: {
    definition: { type_id: "mode", items: [
      { id: 0, name: "停止", ja: "停止", en: "Stop" },
      { id: 2, name: "計測中", ja: "計測中", en: "Measuring" },
    ] },
    selected: 2,
  } };
}

function enumCaption(items, id) {
  const item = items.find(item => item.id === id);
  const label = item && t(item.ja, item.en);
  return "#" + id + " · " + (!item ? t("未解決", "Unresolved")
    : label?.trim() ? label : item.name);
}

function fillEnumOptions(pick, items, id) {
  pick.replaceChildren();
  const missing = !items.some(item => item.id === id);
  if (missing) {
    const option = new Option(enumCaption([], id), id);
    option.disabled = true;
    pick.add(option);
  }
  for (const item of items)
    pick.add(new Option(enumCaption([item], item.id), item.id));
  pick.value = String(id);
  pick.setAttribute("aria-invalid", String(missing));
}

// Single-line inputs discard CR and LF on assignment. Keep the exact source
// attached to its original control, including across list reordering.
function enumTextReader(input, original) {
  const shown = input.value;
  if (original != null && original !== shown) input.title = str(original);
  return () => input.value === shown ? original : input.value;
}

function enumTypeField(id) {
  const input = field(t("型 ID", "Type ID"), id);
  input.id = "enumType";
  const read = enumTextReader(input, id);
  return () => {
    const value = read();
    if (!value.trim()) {
      input.focus();
      throw Error(t("型 ID を入力してください。", "Enter a type ID."));
    }
    return value;
  };
}

function enumSelectForm(spec) {
  const pending = enumLanguageDraft?.itemsDraft;
  const draft = pending?.spec === spec ? pending : null;
  const readType = enumTypeField(spec.definition.type_id);
  const caption = el(panel, "label", t("選択中の項目", "Selected item"));
  const pick = el(panel, "select");
  caption.htmlFor = pick.id = "enumSelected";
  const list = el(panel, "div");
  list.id = "enumItems";
  // Keep references to the original fields across reorder operations.
  // A late IME commit cannot overwrite the next item through a shared input.
  const rows = new Map();
  function items() {
    return Array.from(list.children, row => {
      const { id, read } = rows.get(row);
      const ja = read.ja(), en = read.en();
      return { id, name: read.name(),
        ...(ja != null ? { ja } : {}),
        ...(en != null ? { en } : {}) };
    });
  }
  function refresh() {
    const id = pick.value === "" ? (draft?.selected ?? spec.selected) : Number(pick.value);
    fillEnumOptions(pick, items(), id);
    for (const [row, controls] of rows) {
      controls.up.disabled = !row.previousElementSibling;
      controls.down.disabled = !row.nextElementSibling;
    }
  }
  function addRow(item, edits) {
    const row = el(list, "div", undefined, "enum-item");
    row.dataset.itemId = item.id;
    const bar = el(row, "div", undefined, "row");
    el(bar, "b", "#" + item.id);
    el(bar, "span", undefined, "gap");
    const controls = { item, id: item.id, read: {} };
    rows.set(row, controls);
    for (const [action, symbol, caption, move] of [
      ["up", "↑", t("上へ", "Move up"), () => row.previousElementSibling?.before(row)],
      ["down", "↓", t("下へ", "Move down"), () => row.nextElementSibling?.after(row)],
      ["delete", "×", t("削除", "Delete"), () => { rows.delete(row); row.remove(); }],
    ]) {
      const b = button(bar, symbol, () => {
        if (composing) return;
        move();
        refresh();
        if (action === "delete") next.focus({preventScroll:true});
        else (b.disabled ? controls[action === "up" ? "down" : "up"] : b).focus();
      });
      b.dataset.action = action;
      b.title = caption + " #" + item.id;
      b.setAttribute("aria-label", b.title);
      controls[action] = b;
    }
    for (const [key, text] of [
      ["name", t("原名", "Name")], ["ja", "日本語"], ["en", "English"],
    ]) {
      const label = el(row, "label", text);
      const input = field("", item[key] ?? "", false, label);
      input.dataset.field = key;
      if (key !== "name") input.lang = key;
      controls[key] = input;
      controls.read[key] = enumTextReader(input, item[key]);
      // Restore the edit after binding the original. Reverting to the initial
      // display must still recover its exact CR/LF and absent translations.
      if (edits) input.value = edits[key];
    }
  }
  if (draft) {
    for (const {item, edits} of draft.rows) addRow(item, edits);
  } else {
    for (const item of spec.definition.items) addRow(item);
  }
  refresh();
  list.oninput = (e) => {
    if (!composing && !e.isComposing) refresh();
  };
  list.addEventListener("compositionend", () => queueMicrotask(() => {
    if (list.isConnected && !composing) refresh();
  }));
  const next = field(t("追加する項目の ID", "New item ID"), draft?.newId ?? "");
  next.id = "enumNewId";
  next.inputMode = "numeric";
  list.getDraft = () => ({
    spec, selected: Number(pick.value), newId: next.value,
    rows: Array.from(list.children, row => {
      const {item, name, ja, en} = rows.get(row);
      return {item, edits: {name:name.value, ja:ja.value, en:en.value}};
    }),
  });
  const add = button(panel, t("＋ 項目を追加", "+ Add item"), () => {
    if (composing) return;
    const id = Number(next.value);
    if (!/^(0|[1-9][0-9]{0,9})$/.test(next.value) || id > 4294967295)
      return fail(t("0～4294967295 の整数を指定してください。", "Use an integer from 0 to 4294967295."));
    if (items().some(item => item.id === id))
      return fail(t("既に使われている ID です。", "This ID is already in use."));
    addRow({ id, name: "" });
    next.value = "";
    refresh();
    rows.get(list.lastElementChild).name.focus();
  });
  add.id = "enumAdd";
  el(panel, "p", t("翻訳が空のときは原名を表示します。削除した ID は分岐側でも確認してください。",
    "Blank translations use the original name. Check case mappings after removing an ID."));
  return () => {
    const entries = items();
    const empty = entries.find(item => !item.name.trim());
    if (empty) throw Error("#" + empty.id + t(" の原名を入力してください。", " requires an original name."));
    return { enum_select: {
      definition: { type_id: readType(), items: entries },
      selected: Number(pick.value),
    } };
  };
}

function caseArmValue(text) {
  const value = parse(text);
  if (["number", "boolean", "string"].includes(typeof value)) return value;
  if ((Array.isArray(value) && value.length > 1_000_000) ||
      (Array.isArray(value?.values) && value.values.length > 1_000_000))
    throw Error(t("配列は100万件以内で指定してください。", "Arrays may contain up to 1,000,000 elements."));
  if (Array.isArray(value) && value.every(Number.isFinite)) return value;
  if (value && numericKinds.includes(value.dtype) && Object.keys(value).length === 2) {
    function checked(raw) {
      if (raw !== raw.trim())
        throw Error(t("数値の前後の空白を削除してください。", "Remove surrounding whitespace from numeric values."));
      return numericLiteral(value.dtype, raw);
    }
    if (typeof value.value === "string") return checked(value.value);
    if (Array.isArray(value.values) && value.values.every(x => typeof x === "string")) {
      for (const x of value.values) checked(x);
      return value;
    }
  }
  throw Error(t("分岐には数値、文字列、真偽値、数値配列を指定してください。",
    "Use a number, string, boolean or numeric array for a case value."));
}

function enumCaseForm(n) {
  const spec = n.op.enum_case;
  const readType = enumTypeField(spec.type_id);
  const source = node(n.inputs?.[0])?.op.enum_select;
  const items = source?.definition.type_id === spec.type_id ? source.definition.items : [];
  const list = el(panel, "div");
  list.id = "enumArms";
  const ids = new Set(items.map(item => item.id));
  for (const id of Object.keys(spec.arms)) ids.add(Number(id));
  for (const id of ids) {
    const label = el(list, "label", enumCaption(items, id));
    label.dataset.armId = id;
    const input = field("", str(spec.arms[id]) ?? "", false, label);
    input.placeholder = t("既定値を使用", "Use default");
  }
  const fallback = field(t("既定値（JSON）", "Default (JSON)"), str(spec.default) ?? "");
  fallback.id = "enumDefault";
  el(panel, "p", t("各値は JSON で入力します。空欄は分岐なしです。既定値を省く場合は全項目を設定してください。",
    "Use JSON for values. Leave a case blank to remove it. Without a default every item needs a case."));
  return () => {
    const arms = {};
    for (const row of list.children) {
      const text = row.querySelector("input").value;
      if (text.trim()) arms[row.dataset.armId] = caseArmValue(text);
    }
    const spec = { type_id: readType(), arms };
    if (fallback.value.trim()) spec.default = caseArmValue(fallback.value);
    if (spec.default === undefined &&
        (!Object.keys(arms).length || items.some(item => !Object.hasOwn(arms, item.id))))
      throw Error(t("未設定の項目に値を指定するか、既定値を設定してください。",
        "Specify every missing case or provide a default."));
    checkCaseTypes(arms, spec.default);
    return { enum_case: spec };
  };
}

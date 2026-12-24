// IDE-008. Preview immutable rows and commit only an explicitly selected set.
function openLabelReplacement() {
  if (job || composing || drag || document.querySelector("dialog[open]")) return;
  const owner = project;
  const documents = [owner], names = [name];
  const dialog = el(document.body, "dialog");
  dialog.id = "replaceDialog";
  dialog.setAttribute("aria-labelledby", "replaceTitle");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  const header = el(dialog, "div", undefined, "replaceBar");
  el(header, "h2", t("表示名・注釈の置換", "Replace labels and notes")).id = "replaceTitle";
  button(header, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
  el(dialog, "p", t("「日本語 / English」は言語別に、それ以外は共通として扱います。ID・演算・定数は変更しません。",
    "Labels and notes written as Japanese / English are split by language. Others are shared. IDs, operations and constants stay unchanged."));
  const form = el(dialog, "div", undefined, "replaceBar");
  function control(tag, id, caption) {
    const field = el(el(form, "label", caption), tag);
    field.id = id;
    return field;
  }
  const query = control("input", "replaceQuery", t("検索語", "Find"));
  const replacement = control("input", "replaceWith", t("置換後", "Replace with"));
  const mode = control("select", "replaceMode", t("一致方式", "Match"));
  mode.add(new Option(t("項目全体（空白区切り）", "Whole item (whitespace)"), "whole"));
  mode.add(new Option(t("部分一致", "Substring"), "partial"));
  const languages = el(dialog, "div", undefined, "replaceBar");
  const filters = ["ja","en","shared"].map((id,i) => {
    const field = el(el(languages,"label",["日本語","English",t("共通","Shared")][i]), "input");
    field.type = "checkbox";
    field.checked = true;
    field.value = id;
    return field;
  });
  const preview = button(languages, t("変更を確認", "Preview"), search);
  preview.id = "replacePreview";
  const error = el(dialog, "div");
  error.setAttribute("role","alert");
  error.id = "replaceError";
  const list = el(dialog, "div");
  list.id = "replaceRows";
  const bar = el(dialog, "div", undefined, "replaceBar");
  const summary = el(bar, "span");
  summary.setAttribute("role","status");
  const back = button(bar, t("前へ","Previous"), () => renderPage(-1));
  const next = button(bar, t("次へ","Next"), () => renderPage(1));
  const apply = button(bar, t("選択分を置換","Replace selected"), commit, "primary");
  apply.id = "replaceApply";
  const selected = new Set();
  let rows, page, signature;
  const pageSize = 40;
  function options() {
    return [query.value, replacement.value, mode.value, filters.filter(f => f.checked).map(f => f.value)];
  }
  function clear() {
    rows = [];
    page = 0;
    selected.clear();
    list.replaceChildren();
    summary.textContent = error.textContent = "";
    back.disabled = next.disabled = apply.disabled = true;
  }
  function invalidate() {
    if (!composing && signature !== str(options())) clear();
  }
  for (const field of [query, replacement, mode, ...filters]) {
    field.oninput = invalidate;
    field.addEventListener("compositionend", () => queueMicrotask(invalidate));
  }
  function search() {
    if (composing || !dialog.open) return;
    clear();
    try {
      const [find, text, match, locales] = options();
      signature = str(options());
      rows = planLabels(documents,find,text,match,new Set(locales));
      renderPage(0);
    } catch (e) { error.textContent = e.message; }
  }
  function count() {
    const end = Math.min(rows.length, (page+1)*pageSize);
    summary.textContent = rows.length ? (page*pageSize+1) + "–" + end + " / " + rows.length +
      " · " + selected.size + t(" 件選択"," selected") : t("一致なし","No matches");
    apply.disabled = !selected.size;
    back.disabled = !page;
    next.disabled = end === rows.length;
  }
  function renderPage(delta) {
    if (composing) return;
    page += delta;
    list.replaceChildren();
    for (const row of rows.slice(page*pageSize,(page+1)*pageSize)) {
      const line = el(list, "label");
      const box = el(line,"input",undefined,"replaceCheck");
      box.type = "checkbox";
      box.dataset.node = row.id;
      box.dataset.locale = row.locale;
      box.checked = selected.has(row);
      box.onchange = () => {
        if (box.checked) selected.add(row);
        else selected.delete(row);
        count();
      };
      const detail = el(line,"div");
      el(detail,"small",[names[row.documentIndex],row.scope,row.kind === "note" ? t("注釈","Note") : t("表示名","Label"),row.id,row.locale].join(" · "));
      el(detail,"del",row.before);
      el(detail,"ins",row.after);
    }
    list.scrollTop = 0;
    count();
  }
  function commit() {
    if (composing || !dialog.open || job || !selected.size) return;
    try {
      if (owner !== project || signature !== str(options()))
        throw Error(t("再度変更を確認してください。","Preview the changes again."));
      const [updated] = applyLabels(documents,[...selected]);
      if (new TextEncoder().encode(str(updated)).length > 8*1024*1024)
        throw Error(t("変更後のファイルが 8 MiB を超えます。","Edited file exceeds 8 MiB."));
      change(() => { project = updated; });
      dialog.close();
    } catch (e) { error.textContent = e.message; }
  }
  clear();
  dialog.showModal();
  query.focus();
}

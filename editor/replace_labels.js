// IDE-008. Preview immutable rows and commit only an explicitly selected set.
function openLabelReplacement() {
  if (job || composing || drag || document.querySelector("dialog[open]")) return;
  const owner = project;
  let documents = [owner], names = [name];
  let busy = false;
  const controller = new AbortController();
  const {signal} = controller;
  const dialog = el(document.body, "dialog");
  dialog.id = "replaceDialog";
  dialog.setAttribute("aria-labelledby", "replaceTitle");
  dialog.onclose = () => { controller.abort(); dialog.remove(); };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  const header = el(dialog, "div", undefined, "replaceBar");
  el(header, "h2", t("表示名・注釈の置換", "Replace labels and notes")).id = "replaceTitle";
  button(header, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
  el(dialog, "p", t("「日本語 / English」は言語別に、それ以外は共通として扱います。ID・演算・定数は変更しません。",
    "Labels and notes written as Japanese / English are split by language. Others are shared. IDs, operations and constants stay unchanged."));
  const editor = el(dialog, "fieldset");
  const files = el(el(editor, "label", t("追加の .onm（任意、最大16件）", "Additional .onm files (optional, up to 16)")), "input");
  files.type = "file";
  files.id = "replaceFiles";
  files.accept = ".onm,.json";
  files.multiple = true;
  files.onchange = clear;
  el(editor, "small", t("編集中の変更は元に戻せます。追加文書は変更したコピーを個別に保存します。",
    "Changes in the open project can be undone. Save each edited additional document as a separate copy."));
  const warnings = el(editor, "div");
  warnings.id = "replaceWarnings";
  const form = el(editor, "div", undefined, "replaceBar");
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
  const languages = el(editor, "div", undefined, "replaceBar");
  const filters = ["ja","en","shared"].map((id,i) => {
    const field = el(el(languages,"label",["日本語","English",t("共通","Shared")][i]), "input");
    field.type = "checkbox";
    field.checked = true;
    field.value = id;
    return field;
  });
  const preview = button(languages, t("変更を確認", "Preview"), search);
  preview.id = "replacePreview";
  const error = el(editor, "div");
  error.setAttribute("role","alert");
  error.id = "replaceError";
  const list = el(editor, "div");
  list.id = "replaceRows";
  const bar = el(editor, "div", undefined, "replaceBar");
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
    documents = [owner];
    names = [t("編集中","Open") + " · " + name];
    warnings.replaceChildren();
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
  function wait(active) {
    editor.disabled = busy = active;
    editor.setAttribute("aria-busy",String(active));
  }
  async function search() {
    if (composing || busy || !dialog.open) return;
    clear();
    try {
      const [find, text, match, locales] = options();
      signature = str(options());
      if (files.files.length && find && locales.length) {
        wait(true);
        summary.textContent = t("読込中…","Reading…");
        const additional = await readReplacementFiles(Array.from(files.files), signal);
        if (!dialog.open || owner !== project) return;
        for (const file of additional) {
          documents.push(file.project);
          names.push(file.name);
          if (file.issue) el(warnings, "p", file.name + " · " + file.issue);
        }
      }
      rows = planLabels(documents,find,text,match,new Set(locales));
      renderPage(0);
    } catch (e) {
      clear();
      error.textContent = e.message;
    } finally { wait(false); }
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
      box.dataset.document = row.documentIndex;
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
  async function commit() {
    if (composing || busy || !dialog.open || job || !selected.size) return;
    error.textContent = "";
    wait(true);
    try {
      const stale = () => Error(t("再度変更を確認してください。","Preview the changes again."));
      if (owner !== project || signature !== str(options())) throw stale();
      const before = str(owner);
      const entries = [...selected];
      const indices = new Set(entries.map(row => row.documentIndex));
      const local = indices.delete(0);
      const updated = applyLabels(documents,entries);
      if (local && new TextEncoder().encode(str(updated[0])).length > 8*1024*1024)
        throw Error(t("変更後のファイルが 8 MiB を超えます。","Edited file exceeds 8 MiB."));
      // Prepare every requested copy before making the single undoable edit.
      const copies = indices.size ? await prepareReplacementCopies(updated,[name + ".onm", ...names.slice(1)],indices,signal) : [];
      if (!dialog.open || signal.aborted) return;
      if (project !== owner || before !== str(project) || signature !== str(options()) || composing || job)
        throw stale();
      if (local) {
        change(() => { project = updated[0]; });
        if (project !== updated[0]) throw stale();
      }
      if (!copies.length) return dialog.close();
      editor.remove();
      const downloads = el(dialog, "div");
      downloads.id = "replaceDownloads";
      if (local) el(downloads, "p", t("編集中の文書に適用しました。","Changes applied to the open project."));
      el(downloads, "p", t("閉じる前に各コピーを保存してください。","Save each copy before closing."));
      for (const copy of copies) {
        const save = button(downloads, copy.name, () => downloadBytes(copy.bytes,copy.name), "replaceDownload");
        if (copy.issue) el(downloads, "p", copy.issue);
        if (copy === copies[0]) save.focus();
      }
    } catch (e) { error.textContent = e.message; }
    finally { wait(false); }
  }
  clear();
  dialog.showModal();
  query.focus();
}

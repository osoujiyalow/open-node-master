// Only original indices leave the search dialog. The query, folded text and
// clipped labels are never used as keys in the case table.
function openCaseFind({keys, caption, show, ready, enumerated, clip}) {
  if (!ready() || $("caseFindDialog")) return;
  if (job || dbg.worker) {
    $("hint").textContent = t("実行を終了してから検索してください。", "Finish the run before searching.");
    return;
  }
  const dialog = el(document.body, "dialog");
  dialog.id = "caseFindDialog";
  const title = el(dialog, "h3", t("ケースを検索 · 表示のみ", "Find a case · Preview only"));
  title.id = "caseFindTitle";
  dialog.setAttribute("aria-labelledby", title.id);
  const input = el(dialog, "input");
  input.id = "caseQuery";
  input.autocomplete = "off";
  input.spellcheck = false;
  input.placeholder = enumerated ? t("項目名または ID", "Item label or ID") : t("キーの一部", "Part of the key");
  input.setAttribute("aria-label", input.placeholder);
  const pager = el(dialog, "div");
  pager.id = "caseFindPager";
  const prev = button(pager, t("前へ", "Previous"), () => turn(-1));
  prev.id = "caseFindPrev";
  const status = el(pager, "span");
  status.id = "caseFindStatus";
  status.setAttribute("role", "status");
  const next = button(pager, t("次へ", "Next"), () => turn(1));
  next.id = "caseFindNext";
  const list = el(dialog, "div");
  list.id = "caseMatches";
  button(dialog, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "caseFindClose";

  const limit = 100;
  let query, matches, start;
  function current() {
    return dialog.open && ready() && !composing && input.value === query;
  }
  function turn(direction) {
    if (!current()) return;
    const offset = start + direction * limit;
    if (offset < 0 || offset >= matches.length) return;
    start = offset;
    renderPage();
  }
  function renderPage() {
    const end = Math.min(matches.length, start + limit);
    prev.disabled = start === 0;
    next.disabled = end === matches.length;
    status.textContent = matches.length ? (start + 1) + "–" + end + " / " + matches.length
      : t("該当なし", "No matches");
    list.replaceChildren();
    for (let row = start; row < end; row++) {
      const i = matches[row], key = keys[i];
      const label = !enumerated && key === "" ? t("空文字列", "Empty string") : clip(caption(key), 160);
      const item = button(list, (i + 1) + " · " + label, () => {
        if (!current() || item.parentNode !== list) return;
        show(i);
        dialog.close();
      });
      item.dataset.index = String(i);
    }
    list.scrollTop = 0;
  }
  function filter() {
    if (!dialog.open || !ready() || composing || input.value === query) return;
    query = input.value;
    const needle = query.toLowerCase();
    matches = [];
    keys.forEach((key, i) => {
      if (!needle || key.toLowerCase().includes(needle) ||
          (enumerated && caption(key).toLowerCase().includes(needle))) matches.push(i);
    });
    start = 0;
    renderPage();
  }
  input.oninput = e => { if (!e.isComposing) filter(); };
  input.addEventListener("compositionend", () => queueMicrotask(filter));
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  const redraw = new MutationObserver(() => {
    if (dialog.open && !ready() && !composing) dialog.close();
  });
  redraw.observe($("nodes"), {childList:true});
  dialog.onclose = () => { redraw.disconnect(); dialog.remove(); };
  dialog.showModal();
  filter();
  input.focus();
}

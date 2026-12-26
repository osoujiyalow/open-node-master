// Only original indices leave the search dialog. The query, folded text and
// clipped labels are never used as keys in the case table.
function openCaseFind({keys, caption, show, ready, enumerated, clip, panel = false}) {
  if (!ready() || $("caseFindDialog")) return;
  if (job || dbg.worker) {
    $("hint").textContent = t("実行を終了してから検索してください。", "Finish the run before searching.");
    return;
  }
  const dialog = el(document.body, "dialog");
  dialog.id = "caseFindDialog";
  const title = el(dialog, "h3", panel
    ? t("入力するキーを選択", "Choose a key for this input")
    : t("ケースを検索 · 表示のみ", "Find a case · Preview only"));
  if (panel) el(dialog, "p", t("選択後に入力を適用すると、接続先すべてに同じ値を渡します。",
    "Applying the selected key sends the same value to all connected inputs."));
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
  redraw.observe($(panel ? "dashboard" : "nodes"), {childList:true});
  dialog.onclose = () => { redraw.disconnect(); dialog.remove(); };
  dialog.showModal();
  filter();
  input.focus();
}

// Index only direct selector inputs. One main control can feed several
// selectors. Keep exact strings and preserve the first occurrence of each.
function panelCaseChoices() {
  const byId = new Map(), choices = new Map();
  for (const n of project.graph.nodes) byId.set(n.id, byId.has(n.id) ? null : n);
  for (const n of project.graph.nodes) {
    const spec = n.op.case || n.op.text_branch;
    if (!spec || !n.inputs?.[0] || byId.get(n.id) !== n) continue;
    const source = byId.get(n.inputs[0]);
    if (typeof source?.op.constant !== "string") continue;
    const keys = choices.get(source) || new Set();
    for (const key of Object.keys(spec.arms || {})) keys.add(key);
    if (keys.size) choices.set(source, keys);
  }
  return choices;
}

function addPanelCaseKeys(row, field, node, choices, markPending) {
  const owner = project;
  const original = node.op.constant;
  const keys = [...choices];
  const choose = button(row, t("キーを選択", "Choose key"), () => {
    if (!ready() || document.querySelector("dialog[open]")) return;
    openCaseFind({keys, caption:key => str(key), ready, panel:true, show:i => {
      const key = keys[i];
      if (!ready() || typeof key !== "string") return;
      field.value = key;
      // Textareas round-trip CR and CRLF as LF. Keep the actual key
      // separately until the user edits the text or applies the draft.
      if (key === original) dashboardDrafts.delete(node);
      else dashboardDrafts.set(node, {original, value:field.value, exactKey:key});
      field.removeAttribute("aria-invalid");
      markPending();
    }, clip:(text, limit) => text.length <= limit ? text :
      text.slice(0, limit).replace(/[\uD800-\uDBFF]$/, "") + "…"});
  }, "panelCaseKeys");
  choose.type = "button";
  choose.disabled = field.disabled || !!dbg.worker || !!wire;
  choose.title = t("接続先に登録されたキーを入力欄に入れます", "Fill the input from the connected case keys");
  function ready() {
    return owner === project && node.op.constant === original && field.isConnected &&
      !$("dashboard").hidden && !field.disabled && !composing && !job && !dbg.worker && !wire && !drag;
  }
}

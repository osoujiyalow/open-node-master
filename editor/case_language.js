// The row readers own exact keys and off-page drafts. Retain them only across
// the synchronous language redraw, never across Apply, Undo or a document load.
const caseRowReaders = new WeakMap();
let caseLanguageDrafts;

function languageCaseRows(list, arms) {
  const draft = caseLanguageDrafts?.get(list.closest("#caseFrame, #panel")?.id);
  if (!draft || draft.arms !== arms) {
    const rows = caseRows(list, arms);
    list.classList.add("caseDraftRows");
    caseRowReaders.set(list, {arms, rows});
    return rows;
  }
  const saved = draft.list;
  list.replaceWith(saved);
  for (const key of saved.querySelectorAll("textarea.key"))
    key.setAttribute("aria-label", t("キー", "Key"));
  for (const value of saved.querySelectorAll("input.val"))
    value.setAttribute("aria-label", t("出力値", "Output value"));
  for (const remove of saved.querySelectorAll(".row button"))
    remove.title = t("ケースを削除", "Remove case");
  const prev = saved.querySelector(".casePagePrev");
  if (prev) {
    prev.textContent = t("前へ", "Previous");
    saved.querySelector(".casePageNext").textContent = t("次へ", "Next");
  }
  return draft.rows;
}

function renderCaseLanguage() {
  if (composing) return;
  const drafts = new Map();
  for (const id of ["caseFrame", "panel"]) {
    const root = $(id), list = root?.querySelector(".caseDraftRows");
    const readers = caseRowReaders.get(list);
    if (!readers) continue;
    const scroller = root.closest("aside") || root;
    const fields = [];
    for (const selector of ["#caseDefault", ".caseDraftLabel", ".caseDraftDefault", ".caseDraftAfter"]) {
      const input = root.querySelector(selector);
      if (input) fields.push([selector, input]);
    }
    drafts.set(id, {...readers, list, fields, x:scroller.scrollLeft, y:scroller.scrollTop});
  }
  const enumeration = captureEnumDraft();
  enumLanguageDraft = enumeration;
  caseLanguageDrafts = drafts;
  try {
    render();
  } finally {
    caseLanguageDrafts = undefined;
    enumLanguageDraft = undefined;
  }
  restoreEnumDraft(enumeration);
  for (const [id, draft] of drafts) {
    const root = $(id);
    if (!root?.contains(draft.list)) continue;
    for (const [selector, old] of draft.fields) {
      const input = root.querySelector(selector);
      if (!input) continue;
      input.value = old.value;
      input.setSelectionRange(old.selectionStart, old.selectionEnd, old.selectionDirection);
    }
    (root.closest("aside") || root).scrollTo(draft.x, draft.y);
  }
}

// Transient, scoped to one language change. Do not parse unfinished values
// or move a case arm by its translated label or its order in the selector.
let enumLanguageDraft;
function captureEnumDraft() {
  if (!$("enumType") || selected.size !== 1) return;
  const owner = node([...selected][0]);
  if (!owner || !["enum_select","enum_case"].includes(op(owner))) return;
  const fields = [];
  for (const selector of ["#enumType", "#enumDefault", ".caseDraftLabel", ".caseDraftAfter"]) {
    const input = panel.querySelector(selector);
    if (input) fields.push([selector, input]);
  }
  const arms = new Map();
  for (const row of panel.querySelectorAll("#enumArms [data-arm-id]"))
    arms.set(row.dataset.armId, row.querySelector("input"));
  const view = panel.closest("aside") || panel;
  return {owner, fields, arms, itemsDraft:$("enumItems")?.getDraft(), view, top:view.scrollTop};
}

function restoreEnumDraft(draft) {
  if (!draft || selected.size !== 1 || node([...selected][0]) !== draft.owner) return;
  function copy(input, old) {
    if (!input || !old) return;
    input.value = old.value;
    input.setSelectionRange(old.selectionStart, old.selectionEnd, old.selectionDirection);
  }
  for (const [selector, old] of draft.fields) copy(panel.querySelector(selector), old);
  for (const row of panel.querySelectorAll("#enumArms [data-arm-id]"))
    copy(row.querySelector("input"), draft.arms.get(row.dataset.armId));
  draft.view.scrollTop = draft.top;
}

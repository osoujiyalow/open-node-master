// Keep the original key out of the document state and option values.
// A null key means fallback, distinct from both "default" and the empty string.
const inlineCaseSelection = new WeakMap();

function renderInlineCase(card, n) {
  const enumerated = !!n.op.enum_case;
  const spec = enumerated ? n.op.enum_case : n.op.case;
  const keys = Object.keys(spec.arms ?? {});
  // Equal item numbers in two enum types identify different cases.
  const type = enumerated ? spec.type_id : null;
  const pageSize = 100;
  const hasDefault = spec.default != null;
  const firstIndex = hasDefault ? -1 : 0;
  const size = keys.length - firstIndex;
  const labels = new Map();
  if (enumerated) {
    const source = node(n.inputs?.[0])?.op.enum_select?.definition;
    if (typeof type === "string" && type.trim() && source?.type_id === type &&
        Array.isArray(source.items)) {
      for (const item of source.items) {
        if (!Number.isInteger(item?.id) || item.id < 0 || item.id > 0xffffffff) continue;
        const key = String(item.id);
        // A duplicate ID in a draft must not silently pick one translation.
        const valid = typeof item.name === "string" && item.name.trim() &&
          (item.ja == null || typeof item.ja === "string") &&
          (item.en == null || typeof item.en === "string");
        labels.set(key, valid && !labels.has(key) ? item : null);
      }
    }
  }
  function caption(key) {
    if (!enumerated) return key;
    const item = labels.get(key);
    return enumCaption(item ? [item] : [], item ? item.id : key);
  }
  const saved = inlineCaseSelection.get(n);
  let index = saved && saved.type === type ? Math.max(firstIndex, keys.indexOf(saved.key)) : firstIndex;
  let page = -1;
  const view = el(card, "div", undefined, "inlineCaseBody");
  view.tabIndex = -1; // Keep shortcuts on preview text from reaching the parent graph.
  const toolbar = el(view, "div", undefined, "caseNavigation");
  const previous = button(toolbar, "‹", () => move(-1), "casePrev");
  const select = el(toolbar, "select", undefined, "caseSelect");
  select.setAttribute("aria-label", t("表示するケース", "Case to preview"));
  const next = button(toolbar, "›", () => move(1), "caseNext");
  const find = button(toolbar, t("検索", "Find"), () => {
    if (ready() && !wire && !document.querySelector("dialog[open]"))
      openCaseFind({keys, caption, show, ready, enumerated, clip});
  }, "caseFind");
  find.disabled = !keys.length;
  find.setAttribute("aria-haspopup", "dialog");
  previous.disabled = next.disabled = size < 2;
  select.disabled = size === 0;
  for (const [control, text] of [[previous, t("前のケース", "Previous case")],
    [next, t("次のケース", "Next case")]]) {
    control.title = text;
    control.setAttribute("aria-label", text);
  }
  const details = el(view, "div", undefined, "caseDetails");
  const keyLabel = el(details, "b");
  const keyText = el(details, "code", undefined, "caseKey");
  el(details, "b", t("出力値", "Output"));
  const preview = el(details, "code", undefined, "casePreview");
  preview.setAttribute("aria-live", "polite");
  const footer = el(view, "div", undefined, "caseFooter");
  const status = el(footer, "small");
  if (enumerated)
    el(footer, "small", t("見出しをクリックしてインスペクタで編集", "Click the header to edit in the inspector"));
  else button(footer, t("ケースを編集 ↗", "Edit cases ↗"), () => {
    if (!ready() || !openFrame(n)) return;
    // caseRows uses Object.entries in the same order as keys. Comparing DOM
    // values would collapse distinct CRLF and LF keys into a single match.
    const frame = $("caseFrame");
    if (!frame) return;
    const target = index < 0 || !keys.length ? $("caseDefault")
      : frame.keyAt(index);
    if (!target) return;
    target.focus({preventScroll:true});
    target.setSelectionRange(0, 0);
    target.scrollIntoView({block:"center", inline:"nearest"});
  }, "caseEdit");

  function ready() {
    return !composing && !drag && view.isConnected && node(n.id) === n &&
      (enumerated ? n.op.enum_case : n.op.case) === spec;
  }
  // Clip at a Unicode scalar boundary. Preview text never participates in lookup.
  function clip(text, length) {
    if (text.length <= length) return text;
    const cut = text.charCodeAt(length - 1);
    return text.slice(0, cut >= 0xd800 && cut <= 0xdbff ? length - 1 : length) + "…";
  }
  function drawPreview() {
    if (!size) {
      keyLabel.textContent = t("項目", "Item");
      keyText.textContent = t("ケースがありません", "No cases");
      preview.textContent = "—";
      status.textContent = t("既定値なし", "No default");
      return;
    }
    const first = Math.max(0, Math.floor(index / pageSize) * pageSize);
    if (page !== first) {
      page = first;
      select.replaceChildren();
      if (hasDefault) select.add(new Option(t("既定", "Default"), "default"));
      for (let i = first; i < Math.min(keys.length, first + pageSize); i++) {
        const key = keys[i];
        const label = !enumerated && key === "" ? t("空文字列", "Empty string") : clip(caption(key), 100);
        select.add(new Option((i + 1) + " · " + label, String(i)));
      }
    }
    const fallback = index < 0;
    select.value = fallback ? "default" : String(index);
    const key = fallback ? null : keys[index];
    const value = fallback ? spec.default : spec.arms[key];
    keyLabel.textContent = fallback ? t("既定", "Default") :
      enumerated ? t("項目", "Item") : key === "" ? t("空文字列", "Empty key") : t("キー", "Key");
    keyText.textContent = fallback ? t("一致しない場合", "No matching key") : clip(caption(key), 2048);
    const text = typeof value === "string" ? str(clip(value, 2048)) : brief(value);
    preview.textContent = clip(String(text ?? "—"), 2048);
    status.textContent = (fallback ? t("既定", "Default") : String(index + 1)) + " / " + keys.length +
      (enumerated ? t(" ケース · 表示のみ", " cases · Preview only")
        : t(" ケース · 実行時は配線されたキーを使います", " cases · Execution uses the wired key"));
  }
  function show(i) {
    if (!ready() || !Number.isInteger(i) || i < firstIndex || i >= keys.length) {
      select.value = index < 0 ? "default" : String(index);
      return;
    }
    index = i;
    inlineCaseSelection.set(n, {type, key: i < 0 ? null : keys[i]});
    drawPreview();
  }
  function move(delta) {
    if (size) show((index - firstIndex + delta + size) % size + firstIndex);
  }
  select.onchange = () => show(select.value === "default" ? -1 : Number(select.value));
  view.onpointerdown = e => {
    e.stopPropagation();
    if (composing) e.preventDefault();
  };
  view.ondblclick = view.onwheel = e => e.stopPropagation();
  view.ondrop = view.oncontextmenu = e => {
    e.preventDefault();
    e.stopPropagation();
  };
  view.onkeydown = e => {
    e.stopPropagation();
    if (composing || e.isComposing || e.keyCode === 229 || e.altKey || e.metaKey || e.ctrlKey) return;
    if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
      e.preventDefault();
      move(e.key === "ArrowLeft" ? -1 : 1);
    } else if (e.key === "PageUp" || e.key === "PageDown") {
      e.preventDefault();
      show(Math.max(firstIndex, Math.min(keys.length - 1, Math.max(index, 0) + (e.key === "PageUp" ? -pageSize : pageSize))));
    }
  };
  drawPreview();
}

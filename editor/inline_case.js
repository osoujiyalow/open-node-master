// Keep the original key out of the document state and option values.
// null means fallback, distinct from both "default" and the empty string.
const inlineCaseSelection = new WeakMap();

function renderInlineCase(card, n) {
  const spec = n.op.case;
  const keys = Object.keys(spec.arms);
  const pageSize = 100;
  let index = keys.indexOf(inlineCaseSelection.get(n));
  let page = -1;
  const view = el(card, "div", undefined, "inlineCaseBody");
  view.tabIndex = -1; // Keep shortcuts on preview text from reaching the parent graph.
  const toolbar = el(view, "div", undefined, "caseNavigation");
  const previous = button(toolbar, "‹", () => move(-1), "casePrev");
  const select = el(toolbar, "select", undefined, "caseSelect");
  select.setAttribute("aria-label", t("表示するケース", "Case to preview"));
  const next = button(toolbar, "›", () => move(1), "caseNext");
  previous.disabled = next.disabled = keys.length === 0;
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
  button(footer, t("ケースを編集 ↗", "Edit cases ↗"), () => {
    if (ready()) openFrame(n);
  }, "caseEdit");

  function ready() {
    return !composing && !drag && view.isConnected && node(n.id) === n && n.op.case === spec;
  }
  // Clip at a Unicode scalar boundary. Preview text never participates in lookup.
  function clip(text, length) {
    if (text.length <= length) return text;
    const cut = text.charCodeAt(length - 1);
    return text.slice(0, cut >= 0xd800 && cut <= 0xdbff ? length - 1 : length) + "…";
  }
  function drawPreview() {
    const first = Math.max(0, Math.floor(index / pageSize) * pageSize);
    if (page !== first) {
      page = first;
      select.replaceChildren();
      select.add(new Option(t("既定", "Default"), "default"));
      for (let i = first; i < Math.min(keys.length, first + pageSize); i++) {
        const key = keys[i];
        const label = key === "" ? t("空文字列", "Empty string") : clip(key, 100);
        select.add(new Option((i + 1) + " · " + label, String(i)));
      }
    }
    const fallback = index < 0;
    select.value = fallback ? "default" : String(index);
    const key = fallback ? null : keys[index];
    const value = fallback ? spec.default : spec.arms[key];
    keyLabel.textContent = fallback ? t("既定", "Default") :
      key === "" ? t("空文字列", "Empty key") : t("キー", "Key");
    keyText.textContent = fallback ? t("一致しない場合", "No matching key") : clip(key, 2048);
    const text = typeof value === "string" ? str(clip(value, 2048)) : brief(value);
    preview.textContent = clip(String(text ?? "—"), 2048);
    status.textContent = (fallback ? t("既定", "Default") : String(index + 1)) + " / " + keys.length +
      t(" ケース · 表示のみ", " cases · Preview only");
  }
  function show(i) {
    if (!ready() || !Number.isInteger(i) || i < -1 || i >= keys.length) {
      select.value = index < 0 ? "default" : String(index);
      return;
    }
    index = i;
    inlineCaseSelection.set(n, i < 0 ? null : keys[i]);
    drawPreview();
  }
  function move(delta) {
    show((index + 1 + delta + keys.length + 1) % (keys.length + 1) - 1);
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
      show(Math.max(-1, Math.min(keys.length - 1, Math.max(index, 0) + (e.key === "PageUp" ? -pageSize : pageSize))));
    }
  };
  drawPreview();
}

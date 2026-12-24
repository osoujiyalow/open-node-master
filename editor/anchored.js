// UI-021. The parent is the usable area. Overflow includes both margins.
function anchoredRect(parent, insets, minimum) {
  const {width, height} = parent ?? {};
  const {left, right, top, bottom} = insets ?? {};
  const w = minimum?.width, h = minimum?.height;
  if (![width, height, left, right, top, bottom, w, h].every(n => Number.isFinite(n) && n >= 0))
    throw Error(t("寸法と余白には0以上の有限値を指定してください。",
      "Use finite, nonnegative dimensions and margins."));
  const horizontal = left + right, vertical = top + bottom;
  const requiredWidth = horizontal + w, requiredHeight = vertical + h;
  if (!Number.isFinite(requiredWidth) || !Number.isFinite(requiredHeight))
    throw Error(t("余白を含む寸法が大きすぎます。", "The size including margins is too large."));
  return {
    x:left, y:top,
    width:Math.max(w, width - horizontal),
    height:Math.max(h, height - vertical),
    scrollX:width < requiredWidth,
    scrollY:height < requiredHeight,
  };
}

// Use the browser's own layout pass to follow resizes and scrollbar changes.
// A scroll container keeps the child's margins from collapsing with its own.
function anchorCard(element, insets, minimum) {
  anchoredRect({width:0, height:0}, insets, minimum);
  const {left, right, top, bottom} = insets;
  Object.assign(element.parentElement.style, {
    overflow:"auto", minWidth:"0", minHeight:"0",
  });
  Object.assign(element.style, {
    boxSizing:"border-box",
    margin:top + "px " + right + "px " + bottom + "px " + left + "px",
    width:"calc(100% - " + (left + right) + "px)",
    height:"calc(100% - " + (top + bottom) + "px)",
    minWidth:minimum.width + "px",
    minHeight:minimum.height + "px",
    overflow:"auto",
  });
}

// The popup owns the lifetime of these settings. Rerendering a measurement
// must not disturb a partially edited margin or change another card.
const mirrorLayouts = new WeakMap();
function mirrorLayoutControls(doc, grid) {
  const cards = new Map(Array.from(grid.children, slot => {
    const card = slot.firstElementChild;
    return [card.dataset.terminal,card];
  }));
  const language = doc.documentElement.lang;
  const state = mirrorLayouts.get(doc) ?? {settings:new Map(),drafts:new Map()};
  mirrorLayouts.set(doc,state);
  const prior = doc.getElementById("mirrorSettings");
  const keys = [...cards.keys()];
  if (prior && state.language === language && keys.length === state.keys.length &&
      keys.every((key,i) => key === state.keys[i])) return;

  const defaults = [0,0,0,0,80,60];
  function layout(card,[left,right,top,bottom,width,height]) {
    anchorCard(card,{left,right,top,bottom},{width,height});
  }
  for (const [id,card] of cards) layout(card,state.settings.get(id) ?? defaults);
  state.keys = keys;
  state.language = language;
  const settings = el(doc.body,"details");
  settings.id = "mirrorSettings";
  settings.hidden = !keys.length;
  settings.open = !!prior?.open;
  const previous = doc.getElementById("mirrorTarget")?.value;
  prior?.remove();
  grid.before(settings);
  el(settings,"summary",t("余白と最小サイズ (px)", "Margins and minimum size (px)"));
  const form = el(settings,"section");
  const target = el(el(form,"label",t("出力端子","Output")),"select");
  target.id = "mirrorTarget";
  for (const id of keys) el(target,"option",id).value = id;
  if (cards.has(previous)) target.value = previous;
  const fields = [
    ["Left", "左", "Left"], ["Right", "右", "Right"], ["Top", "上", "Top"],
    ["Bottom", "下", "Bottom"], ["MinWidth", "最小幅", "Min width"], ["MinHeight", "最小高さ", "Min height"]
  ].map(([id,ja,en]) => {
    const field = el(el(form,"label",t(ja,en)),"input");
    field.id = "mirror" + id;
    field.type = "number";
    field.min = "0";
    field.step = "any";
    return field;
  });
  const error = el(settings,"div");
  error.id = "mirrorError";
  error.setAttribute("role","alert");
  target.onchange = () => {
    const values = state.drafts.get(target.value) ?? state.settings.get(target.value) ?? defaults;
    fields.forEach((input,i) => { input.value = values[i]; });
    error.textContent = "";
  };
  form.oninput = e => {
    if (fields.includes(e.target)) state.drafts.set(target.value,fields.map(field => field.value));
  };
  target.onchange();
  button(form,t("適用","Apply"),() => {
    if (!settings.isConnected || !cards.has(target.value)) return;
    try {
      const values = fields.map(field => field.valueAsNumber);
      if (values.some(v => v > 1000000)) throw Error(t("各寸法の上限は100万 pxです。","Use at most 1,000,000 px per dimension."));
      layout(cards.get(target.value), values);
      state.settings.set(target.value,values);
      state.drafts.delete(target.value);
      error.textContent = "";
    } catch (e) { error.textContent = e.message; }
  }).id = "mirrorApply";
}

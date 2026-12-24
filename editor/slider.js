// UI-007. Work in the shortest decimal units of the supplied numbers. This
// avoids rounding 0.15 / 0.1 below a tie and overflowing max - min.
function sliderUnits(min, max, ...values) {
  if (![min, max, ...values].every(Number.isFinite) || min >= max)
    throw Error(t("有限の数値を指定し、上限を下限より大きくしてください。",
      "Use finite numbers with the maximum above the minimum."));
  return decimalUnits([min, max, ...values]);
}

// Convert already validated finite inputs to a shared decimal scale.
function decimalUnits(values) {
  const terms = values.map(value => {
    const [mantissa, exponent = "0"] = String(value).split("e");
    const [whole, fraction = ""] = mantissa.split(".");
    return {digits:BigInt(whole + fraction), power:Number(exponent) - fraction.length};
  });
  const power = Math.min(...terms.map(term => term.power));
  const units = terms.map(term => term.digits * 10n ** BigInt(term.power - power));
  return {units, power};
}

function sliderValue(position, min, max, step) {
  return sliderTick(position, min, max, step, false, 0);
}

// Keyboard and initial values are already in scale units. Do not quantize
// them to the 10,001 positions of the pointer control.
function sliderTick(position, min, max, step, absolute, delta) {
  if (!Number.isFinite(step) || step <= 0)
    throw Error(t("刻みは正の有限値にしてください。", "Use a positive finite step."));
  const {units:[low, high, spacing, requested, one], power} =
    sliderUnits(min, max, step, position, 1);
  const span = high - low;
  const requestedTick = absolute ? requested - low : requested;
  const limit = absolute ? span : one;
  const bounded = requestedTick < 0n ? 0n : requestedTick > limit ? limit : requestedTick;
  const denominator = spacing * limit;
  const nearest = (2n * bounded * span + denominator) / (2n * denominator) + BigInt(delta);
  const last = span / spacing;
  const tick = nearest > last ? last : nearest;
  if (tick <= 0n) return min;
  const chosen = low + tick * spacing;
  if (chosen === high) return max;
  return Number(chosen + "e" + power);
}

function sliderPosition(value, min, max) {
  const {units:[low, high, selected]} = sliderUnits(min, max, value);
  if (selected <= low) return 0;
  if (selected >= high) return 1;
  // Compute the normalized ratio without converting either large integer
  // to a Number. Retain fractional places down to subnormal positions.
  const scaled = (selected - low) * 10n ** 350n / (high - low);
  return Number(scaled + "e-350");
}

// Settings are personal to this node instance. Nothing is saved to .onm.
const sliderSettings = new WeakMap();
function addSlider(row, node, field, name) {
  const open = button(row, t("スライダー", "Slider"), () => {
    if (job || composing || !field.isConnected || $("sliderDialog")) return;
    const owner = project, before = field.value;
    const initial = Number.isFinite(field.valueAsNumber) ? field.valueAsNumber : node.op.constant;
    const settings = sliderSettings.get(node) || [Math.min(initial, 0), Math.max(initial, 100), 1];
    const dialog = el(document.body, "dialog");
    dialog.id = "sliderDialog";
    dialog.setAttribute("aria-labelledby", "sliderTitle");
    dialog.onclose = () => dialog.remove();
    dialog.oncancel = e => { if (composing) e.preventDefault(); };
    el(dialog, "h2", name).id = "sliderTitle";
    const output = el(dialog, "output");
    output.id = "sliderOutput";
    const range = el(dialog, "input");
    range.type = "range";
    range.id = "sliderRange";
    range.min = 0;
    range.max = 10000;
    range.setAttribute("aria-label", name);
    const group = el(dialog, "div", undefined, "sliderSettings");
    function config(id, caption, value) {
      const label = el(group, "label", caption);
      const input = el(label, "input");
      input.type = "number";
      input.step = "any";
      input.value = value;
      input.id = id;
      return input;
    }
    const min = config("sliderMin", t("下限", "Min"), settings[0]);
    const max = config("sliderMax", t("上限", "Max"), settings[1]);
    const step = config("sliderStep", t("刻み", "Step"), settings[2]);
    const error = el(dialog, "div");
    error.id = "sliderError";
    error.setAttribute("role", "alert");
    el(dialog, "p", t("入力欄に反映後、操作パネルで適用または実行してください。",
      "After setting the input, apply or run from the front panel."));
    const actions = el(dialog, "div", undefined, "sliderActions");
    button(actions, t("取消", "Cancel"), () => { if (!composing) dialog.close(); }).id = "sliderCancel";
    let selection;
    const apply = button(actions, t("入力欄に反映", "Set input"), () => {
      if (composing || job || !dialog.open || !Number.isFinite(selection)) return;
      if (!field.isConnected || owner !== project || field.value !== before) {
        error.textContent = t("入力が変わりました。開き直してください。", "Input changed. Reopen the slider.");
        return;
      }
      sliderSettings.set(node, values());
      field.value = str(selection);
      field.dispatchEvent(new Event("input", {bubbles:true}));
      dialog.close();
      field.focus();
    }, "primary");
    apply.id = "sliderApply";
    const values = () => [min.valueAsNumber, max.valueAsNumber, step.valueAsNumber];
    function update(reset, delta = 0) {
      try {
        const [low,high,spacing] = values();
        const value = reset || delta
          ? sliderTick(reset ? initial : selection, low, high, spacing, true, delta)
          : sliderValue(range.valueAsNumber / 10000, low, high, spacing);
        selection = value;
        range.value = Math.round(sliderPosition(value, low, high) * 10000);
        range.setAttribute("aria-valuetext", str(value));
        output.value = str(value);
        error.textContent = "";
        range.disabled = apply.disabled = false;
        return true;
      } catch (e) {
        selection = undefined;
        error.textContent = e.message;
        range.removeAttribute("aria-valuetext");
        output.value = "";
        range.disabled = apply.disabled = true;
        return false;
      }
    }
    range.oninput = () => update(false);
    range.onkeydown = e => {
      if (e.isComposing || composing || e.keyCode === 229) return;
      const delta = ["ArrowRight", "ArrowUp"].includes(e.key) ? 1 :
        ["ArrowLeft", "ArrowDown"].includes(e.key) ? -1 : 0;
      if (!delta) return;
      e.preventDefault();
      update(false, delta);
    };
    for (const control of [min,max,step]) control.oninput = () => update(true);
    update(true);
    dialog.showModal();
    range.focus();
  }, "sliderOpen");
  open.disabled = !!job;
  open.setAttribute("aria-haspopup", "dialog");
}

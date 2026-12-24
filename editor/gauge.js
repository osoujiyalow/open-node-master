// UI-009. Clamp only the needle. The readout retains the measured value.
function gaugeView(value, min, max) {
  const position = sliderPosition(value, min, max);
  const status = value < min ? "low" : value > max ? "high" : "ok";
  const needle = status === "low" ? min : status === "high" ? max : value;
  return {value, needle, position, status};
}

function renderGauge(parent, value, min, max) {
  const view = gaugeView(value, min, max);
  const status = view.status === "low" ? t("下限未満", "Below minimum") :
    view.status === "high" ? t("上限超過", "Above maximum") : t("範囲内", "In range");
  const root = el(parent, "div", undefined, "gaugeView");
  root.dataset.status = view.status;
  root.setAttribute("role", "meter");
  root.setAttribute("aria-label", t("ゲージ", "Gauge"));
  root.setAttribute("aria-valuemin", str(min));
  root.setAttribute("aria-valuemax", str(max));
  root.setAttribute("aria-valuenow", str(view.needle));
  root.setAttribute("aria-valuetext", str(value) + " · " + status);

  const readout = el(root, "div", undefined, "gaugeReadout");
  el(readout, "span", str(value), "gaugeActual");
  el(readout, "span", status, "gaugeStatus").dataset.status = view.status;
  const track = el(root, "div", undefined, "gaugeTrack");
  const offset = view.position * 100 + "%";
  el(track, "div", undefined, "gaugeFill").style.width = offset;
  const needle = el(track, "div", undefined, "gaugeNeedle");
  needle.style.left = offset;
  needle.dataset.value = str(view.needle);
  const labels = el(root, "div", undefined, "gaugeLimits");
  el(labels, "span", str(min));
  el(labels, "span", str(max));
  return root;
}

// Scope preferences to a display object. A second project may reuse its ID.
const gaugePreferences = new WeakMap();
function addGauge(card, node, value, raw, caption) {
  const prefs = gaugePreferences.get(node) ?? {open:false, min:0, max:100};
  const toggle = button(card.querySelector(".dash-name"), t("ゲージ", "Gauge"), () => {
    if (composing) return;
    prefs.open = !prefs.open;
    gaugePreferences.set(node, prefs);
    show();
  }, "gaugeOpen");
  const panel = el(card, "div");
  const chart = el(panel, "div");
  chart.setAttribute("aria-live", "polite");
  const settings = el(panel, "div", undefined, "gaugeSettings");
  function limit(text, cls, initial) {
    const label = el(settings, "label", text);
    const field = el(label, "input", undefined, cls);
    field.type = "number";
    field.step = "any";
    field.value = str(initial);
    field.oninput = show;
    return field;
  }
  const lower = limit(t("下限", "Minimum"), "gaugeMin", prefs.min);
  const upper = limit(t("上限", "Maximum"), "gaugeMax", prefs.max);
  const error = el(panel, "div", undefined, "gaugeError");
  error.setAttribute("role", "alert");
  const format = digitSelector(card, node, show);
  const withUnit = unitSelector(card, node, show);
  function show() {
    raw.textContent = withUnit(format(value));
    raw.title = str(value);
    toggle.setAttribute("aria-expanded", String(prefs.open));
    panel.hidden = !prefs.open;
    chart.replaceChildren();
    error.textContent = "";
    raw.hidden = false;
    if (!prefs.open) return;
    try {
      const min = lower.valueAsNumber, max = upper.valueAsNumber;
      const meter = renderGauge(chart, value, min, max);
      const actual = meter.querySelector(".gaugeActual");
      actual.textContent = withUnit(format(value));
      actual.title = str(value);
      meter.setAttribute("aria-valuetext", withUnit(str(value)) + " · " + meter.querySelector(".gaugeStatus").textContent);
      meter.setAttribute("aria-label", caption + " · " + toggle.textContent);
      Object.assign(prefs, {min, max});
      raw.hidden = true;
    } catch (e) {
      error.textContent = e.message;
    }
  }
  show();
}

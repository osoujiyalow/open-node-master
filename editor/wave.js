// Accumulate decimal intervals without losing nanoseconds at large offsets.
function waveClock(start, interval, count) {
  if (!Number.isFinite(start) || !Number.isFinite(interval) || interval <= 0)
    throw Error(t("有限の開始時刻と正の標本間隔を指定してください。",
      "Use a finite start and a positive finite interval."));
  const {units:[origin,step], power} = decimalUnits([start,interval]);
  const at = index => origin + BigInt(index) * step;
  if (!Number.isFinite(Number(at(Math.max(0,count-1)) + "e" + power)))
    throw Error(t("終了時刻が範囲外です。", "End time is out of range."));
  return index => {
    const value = at(index);
    if (!value) return "0";
    if (power >= 0) return String(value) + "0".repeat(power);
    const digits = String(value < 0n ? -value : value).padStart(1-power, "0");
    const fraction = digits.slice(power).replace(/0+$/, "");
    return (value < 0n ? "-" : "") + digits.slice(0,power) + (fraction ? "." + fraction : "");
  };
}

// Render a bounded trace, but inspect the original samples at full precision.
function wavePlot(parent, values, label, start = 0, interval = 1) {
  const time = waveClock(start, interval, values.length);
  const plot = el(parent, "figure", undefined, "wave");
  const count = values.length;
  const caption = el(plot, "figcaption");
  el(caption, "span", label || t("波形", "Waveform"));
  el(caption, "span", count + t(" 点", count === 1 ? " sample" : " samples"));
  if (!count) {
    el(plot, "div", undefined, "wave-area wave-empty");
    el(plot, "div", undefined, "wave-axis");
    return plot;
  }

  const { min, max, segments, limited } = waveTrace(values);
  const stats = el(plot, "div", undefined, "wave-stats");
  if (min !== null) {
    el(stats, "span", t("最小 ", "Min ") + min);
    el(stats, "span", t("最大 ", "Max ") + max);
  }
  if (limited) el(stats, "span", t("欠測が多いため一部の区間を省略", "Some runs omitted due to frequent gaps"));

  // Halve opposite extremes before subtraction if the span would overflow.
  const factor = Number.isFinite(max - min) ? 1 : 0.5;
  const span = max * factor - min * factor;
  const x = (i) => (count === 1 ? 50 : (100 * i) / (count - 1));
  const y = (i) =>
    span ? 92 - 84 * ((values[i] * factor - min * factor) / span) : 50;
  const area = el(plot, "div", undefined, "wave-area");
  area.tabIndex = 0;
  area.setAttribute("role", "slider");
  area.setAttribute(
    "aria-label",
    (label || t("波形", "Waveform")) + t(" の添字", " sample index"),
  );
  area.setAttribute("aria-valuemin", "0");
  area.setAttribute("aria-valuemax", count - 1);
  area.title = t(
    "ポインターまたは左右キーで値を確認",
    "Move the pointer or use arrow keys to inspect samples",
  );
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 100 100");
  svg.setAttribute("preserveAspectRatio", "none");
  svg.setAttribute("aria-hidden", "true");
  for (const indices of segments) {
    const line = document.createElementNS(ns, "polyline");
    line.setAttribute("points",
      indices.map(i => x(i).toFixed(4) + "," + y(i).toFixed(4)).join(" "));
    svg.append(line);
    // A one-vertex polyline has no stroke. Mark isolated samples explicitly.
    if (indices.length === 1) {
      const dot = el(area, "span", undefined, "wave-dot");
      dot.style.left = x(indices[0]) + "%";
      dot.style.top = y(indices[0]) + "%";
    }
  }
  area.append(svg);
  const marker = el(area, "div", undefined, "wave-marker");
  const ticks = el(plot, "div", undefined, "wave-axis");
  const divisions = Math.min(4, count - 1);
  if (!divisions) el(ticks, "span", time(0) + " s").style.left = "50%";
  else
    for (let j = 0; j <= divisions; j++) {
      const sample = Math.round((j * (count - 1)) / divisions);
      const tick = el(ticks, "span", time(sample) + " s");
      tick.title = tick.textContent;
      tick.style.left = x(sample) + "%";
    }
  const reading = el(plot, "div", undefined, "wave-reading");
  let index;
  function inspect(i) {
    i = Math.max(0, Math.min(count - 1, i));
    if (index === i) return;
    index = i;
    marker.style.left = x(i) + "%";
    const valid = Number.isFinite(values[i]);
    marker.classList.toggle("wave-gap", !valid);
    if (valid) marker.style.setProperty("--wave-y", y(i) + "%");
    reading.textContent = t("添字 ", "Index ") + i + " · " + time(i) + " s · " +
      (valid ? t("値 ", "Value ") + values[i] : t("欠測", "Missing"));
    area.setAttribute("aria-valuenow", i);
    area.setAttribute("aria-valuetext", reading.textContent);
  }
  area.onpointerdown = area.onpointermove = (e) => {
    const rect = area.getBoundingClientRect();
    if (rect.width)
      inspect(Math.round(((count - 1) * (e.clientX - rect.left)) / rect.width));
  };
  area.onkeydown = (e) => {
    const step = Math.max(1, Math.floor(count / 10));
    const next = {
      ArrowLeft: index - 1,
      ArrowDown: index - 1,
      ArrowRight: index + 1,
      ArrowUp: index + 1,
      Home: 0,
      End: count - 1,
      PageUp: index + step,
      PageDown: index - step,
    }[e.key];
    if (typeof next !== "number") return;
    e.preventDefault();
    inspect(next);
  };
  inspect(count - 1);
  return plot;
}

const wavePreferences = new WeakMap();
function dashboardWave(card, values, label, node) {
  const view = el(card, "div");
  const timing = el(card, "div", undefined, "waveTiming");
  function field(name, cls) {
    const input = el(el(timing, "label", name), "input", undefined, cls);
    input.type = "number";
    input.step = "any";
    return input;
  }
  const start = field(t("開始 (秒)", "Start (s)"), "waveStart");
  const interval = field(t("間隔 (秒)", "Interval (s)"), "waveInterval");
  const prefs = wavePreferences.get(node);
  start.value = prefs?.start ?? 0;
  interval.value = prefs?.interval ?? 1;
  button(timing, t("時刻軸を適用", "Apply time axis"), () => {
    if (!composing && timing.isConnected) render();
  }, "waveApply");
  const error = el(card, "div", undefined, "waveError");
  error.setAttribute("role","alert");
  function render() {
    const settings = {start:start.valueAsNumber, interval:interval.valueAsNumber};
    try {
      const next = wavePlot(document.createDocumentFragment(), values, label, settings.start, settings.interval);
      view.replaceChildren(next);
      error.textContent = "";
      wavePreferences.set(node, settings);
    } catch (e) {
      error.textContent = e.message;
    }
  }
  render();
}

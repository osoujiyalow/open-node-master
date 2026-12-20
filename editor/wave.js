// Render a bounded trace, but inspect the original samples at full precision.
function wavePlot(parent, values, label) {
  const plot = el(parent, "figure", undefined, "wave");
  const count = values.length;
  const caption = el(plot, "figcaption");
  el(caption, "span", label || t("波形", "Waveform"));
  el(caption, "span", count + t(" 点", count === 1 ? " sample" : " samples"));
  if (!count) {
    el(plot, "div", t("空の配列", "Empty array"), "wave-empty");
    return plot;
  }

  // Keep both extrema of each bucket in time order so narrow peaks survive.
  const stride = Math.ceil(count / 1024);
  const indices = [0];
  let min = Infinity,
    max = -Infinity;
  for (let start = 0; start < count; start += stride) {
    let lo = start,
      hi = start;
    const end = Math.min(count, start + stride);
    for (let i = start; i < end; i++) {
      if (!Number.isFinite(values[i])) {
        el(
          plot,
          "div",
          t("数値を確認してください", "Invalid sample"),
          "wave-empty",
        );
        return plot;
      }
      if (values[i] < values[lo]) lo = i;
      if (values[i] > values[hi]) hi = i;
    }
    min = Math.min(min, values[lo]);
    max = Math.max(max, values[hi]);
    indices.push(Math.min(lo, hi));
    if (hi !== lo) indices.push(Math.max(lo, hi));
  }
  indices.push(count - 1);
  const stats = el(plot, "div", undefined, "wave-stats");
  el(stats, "span", t("最小 ", "Min ") + min);
  el(stats, "span", t("最大 ", "Max ") + max);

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
  const line = document.createElementNS(ns, "polyline");
  line.setAttribute(
    "points",
    indices.map((i) => x(i).toFixed(4) + "," + y(i).toFixed(4)).join(" "),
  );
  svg.append(line);
  area.append(svg);
  const marker = el(area, "div", undefined, "wave-marker");
  const ticks = el(plot, "div", undefined, "wave-axis");
  const divisions = Math.min(4, count - 1);
  if (!divisions) el(ticks, "span", "0").style.left = "50%";
  else
    for (let j = 0; j <= divisions; j++) {
      const sample = Math.round((j * (count - 1)) / divisions);
      el(ticks, "span", sample).style.left = x(sample) + "%";
    }
  const reading = el(plot, "div", undefined, "wave-reading");
  let index;
  function inspect(i) {
    i = Math.max(0, Math.min(count - 1, i));
    if (index === i) return;
    index = i;
    marker.style.left = x(i) + "%";
    marker.style.setProperty("--wave-y", y(i) + "%");
    reading.textContent =
      t("添字 ", "Index ") + i + t("　値 ", " · Value ") + values[i];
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

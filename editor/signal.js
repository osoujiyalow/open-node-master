"use strict";

// Keep integer seconds separate from fractional seconds until formatting.
function signalStamp({ seconds, nanos }) {
  const time = BigInt(seconds) * 1000000000n + BigInt(nanos);
  const magnitude = time < 0n ? -time : time;
  const fraction = String(magnitude % 1000000000n).padStart(9, "0").replace(/0+$/, "");
  return (time < 0n ? "-" : "") + String(magnitude / 1000000000n) + (fraction ? "." + fraction : "");
}

function openSignal() {
  if (composing || $("signalDialog")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "signalDialog";
  dialog.setAttribute("aria-labelledby", "signalTitle");
  const heading = el(dialog, "div", undefined, "signal-row");
  el(heading, "h2", t("模擬波形と周波数変換", "Waveform and FFT")).id = "signalTitle";
  const close = button(heading, "×", () => { if (!composing) dialog.close(); });
  close.id = "signalClose";
  close.setAttribute("aria-label", t("閉じる", "Close"));
  const config = el(dialog, "div");
  const settings = el(config, "div", undefined, "signal-row");
  function input(id, name, value, type) {
    const label = el(settings, "label", name);
    const field = el(label, "input");
    field.type = type;
    field.value = value;
    field.id = "signal" + id;
    field.required = true;
    return field;
  }
  const seconds = input("Seconds", t("開始時刻（Unix 秒）", "Start (Unix seconds)"), "10", "text");
  const nanos = input("Nanos", t("ナノ秒部分", "Nanoseconds"), "0", "number");
  nanos.min = 0;
  nanos.max = 999999999;
  const dt = input("Dt", t("標本間隔（秒）", "Sample interval (s)"), "0.25", "number");
  dt.step = "any";
  const sampleLabel = el(config, "label", t(
    "実数標本（JSON 配列、最大4096点、欠測は null）",
    "Real samples (JSON array, up to 4096 points, null for gaps)",
  ));
  const samples = el(sampleLabel, "textarea");
  samples.id = "signalSamples";
  samples.rows = 2;
  samples.spellcheck = false;
  samples.value = "[0,1,0,-1]";
  const toolbar = el(dialog, "div", undefined, "signal-row");
  const run = button(toolbar, t("波形表示と FFT 往復", "Plot and run FFT round trip"), calculate, "primary");
  run.id = "signalRun";
  const axis = el(toolbar, "select");
  axis.id = "signalAxis";
  axis.setAttribute("aria-label", t("時間軸", "Time axis"));
  axis.add(new Option(t("相対時刻（秒）", "Relative time (s)"), "relative"));
  axis.add(new Option(t("絶対時刻（Unix 秒）", "Absolute time (Unix s)"), "absolute"));
  const status = el(dialog, "div");
  status.id = "signalStatus";
  status.setAttribute("role", "status");
  const error = el(dialog, "div");
  error.id = "signalError";
  error.setAttribute("role", "alert");
  const output = el(dialog, "div");
  output.id = "signalOutput";
  const graph = el(output, "div");
  graph.id = "signalPlot";
  const summary = el(output, "div", undefined, "signal-row");
  const metric = el(summary, "b");
  metric.id = "signalMaxError";
  const pager = el(summary, "div", undefined, "signal-row");
  pager.id = "signalPages";
  const prev = button(pager, t("前へ", "Previous"), () => show(offset - 50));
  prev.id = "signalPrevious";
  const range = el(pager, "span");
  const next = button(pager, t("次へ", "Next"), () => show(offset + 50));
  next.id = "signalNext";
  const table = el(output, "table");
  table.id = "signalTable";
  const header = el(el(table, "thead"), "tr");
  for (const title of ["#", t("相対秒", "Relative s"), t("Unix 秒", "Unix s"), t("標本", "Sample"),
    t("FFT（実部, 虚部）", "FFT (Re, Im)"), t("逆 FFT（実部, 虚部）", "Inverse (Re, Im)")])
    el(header, "th", title).scope = "col";
  const rows = el(table, "tbody");
  rows.id = "signalResults";
  let controller, report, offset;

  function clear() {
    controller?.abort();
    controller = report = null;
    rows.replaceChildren();
    graph.replaceChildren();
    metric.textContent = error.textContent = status.textContent = range.textContent = "";
    output.hidden = true;
    run.disabled = false;
  }
  config.oninput = clear;
  axis.onchange = plot;
  dialog.onkeydown = e => e.stopPropagation();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { clear(); dialog.remove(); };
  clear();
  dialog.showModal();

  async function calculate() {
    if (composing || run.disabled) return;
    clear();
    const active = controller = new AbortController();
    const current = () => dialog.open && controller === active;
    try {
      if (!/^-?[0-9]+$/.test(seconds.value) || !nanos.checkValidity() || !dt.checkValidity() || dt.valueAsNumber <= 0)
        throw Error(t("整数秒、ナノ秒（0～999999999）、正の標本間隔を入力してください。",
          "Use whole seconds, 0–999999999 nanoseconds and a positive sample interval."));
      if (samples.value.length > 262144 || seconds.value.length > 32) throw Error(t("入力が長すぎます。", "Input too long."));
      let values;
      try { values = JSON.parse(samples.value); } catch { /* Report the expected format below. */ }
      if (!Array.isArray(values) || values.length > 4096 || !values.every(x => x === null || Number.isFinite(x)))
        throw Error(t("数値または null の配列を4096点以内で入力してください。", "Enter up to 4096 numbers or nulls as a JSON array."));
      const request = {seconds: seconds.value, nanos: nanos.valueAsNumber, dt: dt.valueAsNumber, samples: values};
      run.disabled = true;
      status.textContent = t("計算中…", "Calculating…");
      const data = await requestDocument(new TextEncoder().encode(str(request)).buffer,
        {signalAnalysis: true}, active.signal);
      if (!current()) return;
      report = {...data, samples: values};
      status.textContent = values.length + t(" 点 · 窓処理なし", " samples · No window");
      if (data.issue)
        error.textContent = "[" + data.issue + "] " + (values.length
          ? t("欠測があるため周波数変換を行いません。", "FFT skipped because of missing samples.")
          : t("標本がないため周波数変換を行いません。", "FFT skipped because there are no samples."));
      else
        metric.textContent = t("最大複素絶対誤差 ", "Maximum absolute complex error ") + data.max_error;
      plot();
      show(0);
      output.hidden = false;
    } catch (e) {
      if (!current()) return;
      clear();
      error.textContent = e.message;
    } finally {
      if (current()) run.disabled = false;
    }
  }

  function show(start) {
    if (!report || composing || start < 0) return;
    const { samples, times, absolute, bins, inverse } = report;
    offset = start;
    const end = Math.min(samples.length, start + 50);
    rows.replaceChildren();
    table.hidden = !samples.length;
    pager.hidden = samples.length <= 50;
    prev.disabled = start === 0;
    next.disabled = end === samples.length;
    range.textContent = (start + 1) + "–" + end + " / " + samples.length;
    for (let i = start; i < end; i++) {
      const row = el(rows, "tr");
      for (const value of [i, times[i], signalStamp(absolute[i]), samples[i] ?? "—",
        bins[i]?.join(", ") ?? "—", inverse[i]?.join(", ") ?? "—"]) el(row, "td", value);
    }
  }

  function plot() {
    if (!report) return;
    const { samples, times, absolute, segments } = report;
    graph.replaceChildren();
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    graph.append(svg);
    svg.setAttribute("viewBox", "0 0 800 225");
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", t("時間と振幅", "Time and amplitude"));
    function draw(tag, attrs, text) {
      const child = document.createElementNS(svg.namespaceURI, tag);
      for (const [key, value] of Object.entries(attrs)) child.setAttribute(key, value);
      if (text !== undefined) child.textContent = text;
      svg.append(child);
    }
    draw("path", {d:"M100 29V176H745", class:"signal-axes"});
    draw("text", {x:100, y:18}, t("振幅", "Amplitude"));
    draw("text", {x:420, y:218, "text-anchor":"middle"}, axis.selectedOptions[0].text);
    if (!times.length) return;
    const absoluteAxis = axis.value === "absolute";
    const x = i => 100 + 645 * (times[i] / (times.at(-1) || 1));
    // Absolute timestamps are labels only. Keep tiny steps visible even with a large epoch.
    const ticks = Math.min(times.length, absoluteAxis ? 2 : 5);
    for (let j = 0; j < ticks; j++) {
      const i = Math.round(j * (times.length - 1) / Math.max(1, ticks - 1));
      const time = absoluteAxis ? signalStamp(absolute[i]) : times[i];
      draw("text", {x:x(i), y:196, "text-anchor": j === 0 ? "start" : j === ticks-1 ? "end" : "middle"}, time);
    }
    const finite = samples.filter(Number.isFinite);
    if (!finite.length) return;
    const low = Math.min(...finite), high = Math.max(...finite);
    const scale = Math.max(Math.abs(low), Math.abs(high)) || 1;
    const y = value => high === low ? 103 : 176 - 147 * ((value / scale - low / scale) / (high / scale - low / scale));
    for (const value of new Set([low, high]))
      draw("text", {x:91, y:y(value)+4, "text-anchor":"end"}, Number(value.toPrecision(5)));
    // Two SVG paths cover every segment, including isolated samples.
    let lines = "", dots = "";
    for (const [start, end] of segments) {
      for (let i = start; i < end; i++) {
        const point = x(i) + " " + y(samples[i]);
        lines += (i === start ? "M" : "L") + point;
        dots += "M" + point + "h0";
      }
    }
    draw("path", {class:"signal-lines", d:lines});
    draw("path", {class:"signal-dots", d:dots});
  }
}

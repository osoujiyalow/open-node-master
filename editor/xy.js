// UI-015. The original sample indices define both the path and hit testing.
function renderXY(canvas, xs, ys, index) {
  const steps = xyStrokes(canvas, xs, ys, index);
  let result;
  do { result = steps.next(); } while (!result.done);
  return result.value;
}

function* xyStrokes(canvas, xs, ys, index) {
  if (!Array.isArray(xs) || !Array.isArray(ys) || xs.length !== ys.length)
    throw Error(t("X と Y は同じ長さの配列にしてください。",
      "X and Y must be arrays of the same length."));
  const count = xs.length;
  const left = 124, right = 858, top = 36, bottom = 388;
  function axis(values, start, end) {
    let low = count ? Infinity : 0, high = count ? -Infinity : 1;
    for (let i = 0; i < count; i++) {
      const value = values[i];
      if (!Number.isFinite(value))
        throw Error(t("有限の数値を指定してください。添字 ", "Expected a finite number at index ") + i);
      if (value < low) low = value;
      if (value > high) high = value;
    }
    // Scale before subtracting only when opposite extremes would overflow.
    // Dividing first also keeps subnormal spans usable.
    const factor = Number.isFinite(high - low) ? 1 : 0.5;
    const origin = low * factor, span = high * factor - origin;
    function project(i) {
      const ratio = span ? (values[i] * factor - origin) / span : 0.5;
      return start + (end - start) * ratio;
    }
    return {low, high, project};
  }
  const x = axis(xs, left, right), y = axis(ys, bottom, top);
  function point(i) {
    if (!Number.isInteger(i) || i < 0 || i >= count)
      throw Error(t("点の添字が範囲外です。", "Point index is out of range."));
    return [x.project(i), y.project(i)];
  }

  canvas.width = 900;
  canvas.height = 450;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw Error(t("描画領域を作成できません。", "Cannot create a drawing area."));
  ctx.fillStyle = "#fff";
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.strokeStyle = "#e1eaf1";
  ctx.beginPath();
  for (let k = 0; k <= 8; k++) {
    const px = left + (right - left) * k / 8;
    const py = top + (bottom - top) * k / 8;
    ctx.moveTo(px, top);
    ctx.lineTo(px, bottom);
    ctx.moveTo(left, py);
    ctx.lineTo(right, py);
  }
  ctx.stroke();
  ctx.strokeStyle = "#617c93";
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.moveTo(left, top);
  ctx.lineTo(left, bottom);
  ctx.lineTo(right, bottom);
  ctx.stroke();
  ctx.fillStyle = "#294b65";
  ctx.font = "600 16px system-ui";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText("X", (left + right) / 2, bottom + 34);
  ctx.fillText("Y", left, 16);
  ctx.font = "14px monospace";
  ctx.textAlign = "right";
  const label = value => Object.is(value, -0) ? "-0" : String(value);
  if (y.low === y.high) ctx.fillText(label(y.low), left - 14, (top + bottom) / 2, left - 20);
  else {
    ctx.fillText(label(y.low), left - 14, bottom, left - 20);
    ctx.fillText(label(y.high), left - 14, top, left - 20);
  }
  if (x.low === x.high) {
    ctx.textAlign = "center";
    ctx.fillText(label(x.low), (left + right) / 2, bottom + 16);
  } else {
    ctx.fillText(label(x.high), right, bottom + 24);
    ctx.textAlign = "left";
    ctx.fillText(label(x.low), left, bottom + 24);
  }
  if (!count) return {point};

  // Bound each stroke and repeat its last vertex to keep every segment.
  ctx.strokeStyle = "#087f78";
  ctx.lineWidth = 2.5;
  ctx.lineJoin = "round";
  ctx.lineCap = "round";
  for (let first = 0; first < count - 1; first += 1024) {
    const last = Math.min(first + 1024, count - 1);
    ctx.beginPath();
    ctx.moveTo(x.project(first), y.project(first));
    for (let i = first + 1; i <= last; i++)
      ctx.lineTo(x.project(i), y.project(i));
    ctx.stroke();
    if (last < count - 1) yield last + 1;
  }
  // The start circle remains visible behind the end square on closed paths.
  ctx.fillStyle = "#087f78";
  ctx.beginPath();
  ctx.arc(...point(0), 8, 0, Math.PI * 2);
  ctx.fill();
  ctx.fillStyle = "#193f69";
  ctx.strokeStyle = "#fff";
  ctx.lineWidth = 1.5;
  const [endX, endY] = point(count - 1);
  ctx.fillRect(endX - 4, endY - 4, 8, 8);
  ctx.strokeRect(endX - 4, endY - 4, 8, 8);
  if (Number.isInteger(index) && index >= 0 && index < count) {
    ctx.beginPath();
    ctx.arc(...point(index), 11, 0, Math.PI * 2);
    ctx.strokeStyle = "#c4571c";
    ctx.lineWidth = 3;
    ctx.stroke();
  }
  return {point};
}

function addXY(card, node, outputs, displays, label) {
  const open = button(card, t("XY グラフ", "XY plot"), () => {
    if ($("xyDialog") || composing || !open.isConnected) return;
    const choices = displays.filter(d => Array.isArray(outputs[d.id]));
    const dialog = el(document.body, "dialog");
    dialog.id = "xyDialog";
    dialog.setAttribute("aria-labelledby", "xyTitle");
    let frame;
    dialog.onclose = () => {
      cancelAnimationFrame(frame);
      dialog.remove();
    };
    const heading = el(dialog, "div", undefined, "xyBar");
    el(heading, "h2", t("XY グラフ", "XY plot")).id = "xyTitle";
    button(heading, t("閉じる", "Close"), () => dialog.close());
    const axes = el(dialog, "div", undefined, "xyBar");
    function axis(key, selected) {
      const caption = el(axes, "label", key);
      const select = el(caption, "select");
      select.id = "xy" + key;
      for (const item of choices) {
        const display = label(item);
        select.add(new Option((item.id === display ? display : display + " · " + item.id) +
          " (" + outputs[item.id].length + ")", item.id));
      }
      select.value = selected.id;
      select.onchange = plot;
      return select;
    }
    const x = axis("X", choices.find(d => d !== node && outputs[d.id].length === outputs[node.id].length) ?? node);
    const y = axis("Y", node);
    const error = el(dialog, "div");
    error.id = "xyError";
    error.setAttribute("role","alert");
    const canvas = el(dialog, "canvas");
    canvas.id = "xyCanvas";
    canvas.setAttribute("aria-label", t("測定順の XY 軌跡", "XY path in sample order"));
    const background = document.createElement("canvas");
    const caption = el(dialog, "div", undefined, "xyBar");
    el(caption, "small", t("● 始点　■ 終点　○ 選択中", "● Start　■ End　○ Selected"));
    const value = el(caption, "output");
    value.id = "xyValue";
    const index = el(dialog, "input");
    index.type = "range";
    index.id = "xyIndex";
    index.min = "0";
    index.setAttribute("aria-label", t("標本番号", "Sample index"));
    index.oninput = mark;
    let view, xs, ys;
    function mark() {
      if (!view) return;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(background,0,0);
      if (!xs.length) {
        value.value = t("空の配列", "Empty array");
        return;
      }
      const i = index.valueAsNumber;
      ctx.beginPath();
      ctx.arc(...view.point(i), 11, 0, Math.PI * 2);
      ctx.strokeStyle = "#c4571c";
      ctx.lineWidth = 3;
      ctx.stroke();
      value.value = "#" + i + "　X " + str(xs[i]) + "　Y " + str(ys[i]);
    }
    function plot() {
      cancelAnimationFrame(frame);
      view = null;
      xs = outputs[x.value];
      ys = outputs[y.value];
      value.value = error.textContent = "";
      canvas.hidden = index.disabled = true;
      const steps = xyStrokes(background, xs, ys, null);
      index.max = Math.max(0, xs.length - 1);
      index.value = "0";
      canvas.width = 900;
      canvas.height = 450;
      // Keep plot changes and Close responsive on crossing-heavy paths.
      function advance() {
        if (!dialog.open || !dialog.isConnected) return;
        try {
          const start = performance.now();
          let chunk;
          for (let batch = 0; batch < 4; batch++) {
            chunk = steps.next();
            if (chunk.done || performance.now() - start >= 8) break;
          }
          canvas.hidden = false;
          if (chunk.done) {
            view = chunk.value;
            index.disabled = !xs.length;
            mark();
          } else {
            canvas.getContext("2d").drawImage(background,0,0);
            value.value = t("描画中 ", "Drawing ") + chunk.value + " / " + xs.length;
            frame = requestAnimationFrame(advance);
          }
        } catch (e) {
          canvas.hidden = true;
          error.textContent = e.message;
        }
      }
      advance();
    }
    canvas.onclick = e => {
      if (!view || !xs.length) return;
      const box = canvas.getBoundingClientRect();
      const px = (e.clientX - box.left) * canvas.width / box.width;
      const py = (e.clientY - box.top) * canvas.height / box.height;
      let best = Infinity, chosen = 0;
      for (let i = 0; i < xs.length; i++) {
        const [a,b] = view.point(i);
        const distance = (a-px)**2 + (b-py)**2;
        if (distance < best) { best = distance; chosen = i; }
      }
      index.value = chosen;
      mark();
    };
    dialog.showModal();
    plot();
  }, "xyOpen");
  open.setAttribute("aria-haspopup", "dialog");
}

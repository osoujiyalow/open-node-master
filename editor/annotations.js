// ED-019. Annotations live in the layout, never in the graph or node selection.
function annotationItems() {
  const notes = project.layout?.annotations?.[layoutKey()];
  return Array.isArray(notes) ? notes.filter(note =>
    typeof note?.id === "string" && note.id && typeof note.text === "string" &&
    note.text.trim() && Number.isFinite(note.x) && Number.isFinite(note.y)) : [];
}

function writeAnnotation(note, patch) {
  const key = layoutKey(), annotations = project.layout.annotations ?? {};
  const notes = annotations[key] ?? [];
  if (typeof annotations !== "object" || Array.isArray(annotations) || !Array.isArray(notes))
    return fail(t("注釈の配置情報を確認してください。", "Check the annotation layout."));
  if (note && !notes.includes(note)) return;
  change(() => {
    const updated = note
      ? patch ? notes.map(n => n === note ? { ...n, ...patch } : n)
              : notes.filter(n => n !== note)
      : [...notes, patch];
    project.layout.annotations = { ...annotations, [key]: updated };
  });
}

function addAnnotation(clientX, clientY) {
  const canvas = $("canvas").getBoundingClientRect();
  const x = Math.min(clientX - canvas.left, canvas.width - 216 * scale);
  const y = Math.min(clientY - canvas.top, canvas.height - 136 * scale);
  const point = { x: (Math.max(0, x) - dx) / scale, y: (Math.max(0, y) - dy) / scale };
  if (Number.isFinite(point.x) && Number.isFinite(point.y))
    annotationEditor(null, point);
}

function annotationEditor(note, point) {
  if (composing || drag || $("annotationDialog") || $("caseFrame") || !$("dashboard").hidden) return;
  const owner = current();
  const dialog = el(document.body, "dialog");
  dialog.id = "annotationDialog";
  dialog.setAttribute("aria-labelledby", "annotationHeading");
  el(dialog, "h2", note ? t("注釈を編集", "Edit annotation")
    : t("注釈を追加", "Add annotation")).id = "annotationHeading";
  const input = el(dialog, "textarea");
  input.id = "annotationText";
  input.setAttribute("aria-label", t("本文", "Text"));
  input.rows = 6;
  input.value = note?.text ?? "";
  const error = el(dialog, "div", "", "annotation-error");
  error.setAttribute("role", "alert");
  const row = el(dialog, "div", undefined, "row");
  if (note) {
    button(row, t("削除", "Delete"), () => {
      if (composing) return;
      dialog.close();
      if (current() === owner) writeAnnotation(note, null);
    }, "error").id = "annotationDelete";
  }
  el(row, "span", undefined, "gap");
  button(row, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  }).id = "annotationCancel";
  button(row, t("適用", "Apply"), () => {
    if (composing || current() !== owner) return;
    const text = input.value;
    if (!text.trim()) {
      error.textContent = t("本文を入力してください。", "Enter annotation text.");
      input.focus();
      return;
    }
    dialog.close();
    if (note) {
      if (text !== note.text) writeAnnotation(note, { text });
    } else {
      const id = "note-" + crypto.getRandomValues(new Uint32Array(4)).join("-");
      writeAnnotation(null, { id, text, ...point });
    }
  }, "primary").id = "annotationApply";
  dialog.oncancel = event => { if (composing) event.preventDefault(); };
  dialog.onclose = () => dialog.remove();
  dialog.showModal();
  input.focus();
}

function renderAnnotations() {
  const layer = $("annotations") || el($("world"), "div");
  layer.id = "annotations";
  layer.replaceChildren();
  for (const note of annotationItems()) {
    const card = el(layer, "div", undefined, "annotation");
    card.dataset.annotationId = note.id;
    const place = (x, y) => {
      card.style.left = x + "px";
      card.style.top = y + "px";
    };
    place(note.x, note.y);
    card.onpointerdown = e => e.stopPropagation();
    card.oncontextmenu = e => { e.stopPropagation(); e.preventDefault(); };
    const bar = el(card, "div", undefined, "row");
    const handle = el(bar, "span", t("⠿ 注釈", "⠿ Note"), "annotation-handle");
    const edit = () => annotationEditor(note);
    button(bar, t("編集", "Edit"), edit);
    const body = el(card, "div", note.text, "annotation-body");
    body.ondblclick = edit;
    body.onwheel = e => {
      if (body.scrollHeight > body.clientHeight) e.stopPropagation();
    };
    handle.onpointerdown = start => {
      if (start.button || !start.isPrimary || composing || drag || wire || start.defaultPrevented) return;
      start.preventDefault();
      const id = start.pointerId;
      handle.setPointerCapture(id);
      const point = event => ({
        x: note.x + (event.clientX - start.clientX) / scale,
        y: note.y + (event.clientY - start.clientY) / scale,
      });
      handle.onpointermove = event => {
        if (event.pointerId !== id) return;
        event.stopPropagation();
        const { x, y } = point(event);
        place(x, y);
      };
      handle.onpointerup = event => {
        if (event.pointerId !== id) return;
        event.stopPropagation();
        const rect = $("canvas").getBoundingClientRect();
        const { x, y } = point(event);
        if (composing || event.clientX < rect.left || event.clientX >= rect.right ||
            event.clientY < rect.top || event.clientY >= rect.bottom ||
            !Number.isFinite(x) || !Number.isFinite(y) ||
            Math.hypot(event.clientX - start.clientX, event.clientY - start.clientY) < 3) return;
        writeAnnotation(note, { x, y });
      };
      handle.onlostpointercapture = () => {
        place(note.x, note.y);
        handle.onpointermove = handle.onpointerup = handle.onlostpointercapture = null;
      };
    };
  }
}

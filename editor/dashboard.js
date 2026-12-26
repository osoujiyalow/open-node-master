"use strict";

// Drafts belong to node objects, never to IDs shared by unrelated projects.
const dashboardDrafts = new WeakMap();
let dashboardFields = [];

function dashboardApply(run = false) {
  if (composing || job || $("dashboard").hidden) return false;
  // The run may sample a press, but a draft, an undo record or a file never does.
  const held = [];
  for (const {node, hold} of dashboardFields) {
    if (run && hold?.active()) held.push(node.id);
    hold?.release();
  }
  const updates = [];
  const corrections = [];
  rangeNotices.delete(project);
  for (const { node, read, bounds } of dashboardFields) {
    try {
      const checked = bounds ? bounds(read()) : {value:read()};
      const { value, correction } = checked;
      if (correction) corrections.push([node.id, correction]);
      const original = node.op.enum_select?.selected ?? node.op.bool_tensor?.values ?? node.op.rng_state?.state ?? node.op.constant;
      if (str(value) !== str(original)) updates.push([node, value]);
    } catch (e) {
      // Discard stale outputs without committing drafts. report() rebuilds the
      // controls from dashboardDrafts, so focus the replacement field.
      const layout = panelLayouts.get(project);
      if (layout?.tabbed) layout.page = "inputs";
      result = null;
      trace = false;
      draw();
      report();
      // report() recreates the controls. Reveal a rejected draft before focus.
      const { field } = dashboardFields.find(entry => entry.node === node);
      field.setAttribute("aria-invalid", "true");
      $("dashError").textContent = node.id + " · " + e.message;
      field.focus();
      return false;
    }
  }
  // Validate the entire panel before changing the graph. Undo restores one run's inputs.
  for (const { node } of dashboardFields) dashboardDrafts.delete(node);
  if (corrections.length) rangeNotices.set(project, corrections);
  if (updates.length) {
    change(() => {
      for (const [node, value] of updates) {
        if (node.op.enum_select) node.op.enum_select.selected = value;
        else if (node.op.bool_tensor) node.op.bool_tensor.values = value;
        else if (node.op.rng_state) node.op.rng_state.state = value;
        else node.op.constant = value;
      }
    });
  } else if (!run) dashboard();
  if (run) execute(true, undefined, undefined, false, false, held);
  return true;
}

function dashboard() {
  syncPanelMirror();
  const root = $("dashboard");
  for (const entry of dashboardFields) entry.hold?.release();
  if (root.hidden) {
    root.replaceChildren();
    dashboardFields = [];
    return;
  }
  if (composing) {
    // A worker can finish while an IME candidate list is still open.
    document.addEventListener(
      "compositionend",
      () => setTimeout(dashboard, 0),
      { once: true },
    );
    return;
  }
  const inputs = project.graph.nodes.filter((n) => ["constant", "enum_select", "bool_tensor", "rng_state"].includes(op(n)));
  const displays = project.graph.nodes.filter((n) => op(n) === "display");
  const label = (n) => {
    const parts = n.label?.split(" / ");
    return parts?.length === 2 ? t(...parts) : n.label || n.id;
  };
  const kind = (value) =>
    isByteVector(value) ? t("バイト列 (u8[])", "Bytes (u8[])") : value?.dtype || (Array.isArray(value)
      ? t("数値配列", "Array")
      : typeof value === "number"
        ? t("数値", "Number")
        : typeof value === "boolean"
          ? t("真偽値", "Boolean")
          : t("文字列", "Text"));
  const heading = (parent, text, count) => {
    const h = el(parent, "h3", text);
    el(h, "span", count, "dash-count");
    return h;
  };

  rememberPanelViewport(root.querySelector(".freePanel"));
  // Keep keyboard actions in the panel when Apply or Run replaces the
  // focused button. Otherwise Delete would reach a selected diagram node.
  if (splitView() && root.contains(document.activeElement)) root.focus({preventScroll:true});
  root.replaceChildren();
  const toolbar = el(root, "div", undefined, "dash-toolbar");
  el(toolbar, "h2", t("操作パネル", "Front panel"));
  el(toolbar, "span", t("メイン", "Main"), "dash-scope");
  el(toolbar, "span", undefined, "gap");
  const pending = el(toolbar, "small");
  function markPending() {
    const changed = inputs.some(n => dashboardDrafts.has(n));
    diagramAccess(changed);
    pending.textContent = changed && splitView()
      ? t("配線図を編集するには入力を適用または戻してください", "Apply or reset inputs to edit the diagram")
      : changed
      ? t("未適用の変更あり", "Unapplied changes")
      : "";
  }
  const reset = button(toolbar, t("入力を戻す", "Reset inputs"), () => {
    if (composing) return;
    rangeNotices.delete(project);
    inputs.forEach((n) => dashboardDrafts.delete(n));
    dashboard();
  });
  const apply = button(toolbar, t("適用", "Apply"), () => dashboardApply());
  apply.id = "dashApply";
  const run = button(
    toolbar,
    t("▶  適用して実行", "▶  Apply & run"),
    () => dashboardApply(true),
    "primary",
  );
  run.id = "dashRun";
  const mirror = button(toolbar, t("出力を別画面で表示", "Open monitor"), openPanelMirror);
  mirror.id = "dashMirror";
  mirror.title = t("現在の出力端子でモニターを開く・更新する", "Open or refresh the monitor with current outputs");
  reset.disabled = apply.disabled = !inputs.length || !!job;
  run.disabled = !!job;

  const alert = el(root, "div", undefined, "dash-alert");
  alert.id = "dashError";
  alert.setAttribute("role", "alert");
  if ($("report").classList.contains("error"))
    alert.textContent = $("report").textContent;
  showCorrections(root);
  if (result?.held?.length)
    el(root, "div", heldSummary(result.held), "heldNotice");
  const body = el(root, "div", undefined, "dash-body");
  const controls = el(body, "div", undefined, "dash-inputs");
  heading(controls, t("入力", "Inputs"), inputs.length);
  if (!inputs.length)
    el(
      controls,
      "p",
      t(
        "メインに定数ノードを追加してください。",
        "Add a Constant to the main graph.",
      ),
    );
  const addPanelLocate = panelLocator();
  const caseChoices = panelCaseChoices();
  dashboardFields = inputs.map((node, index) => {
    const enumeration = node.op.enum_select;
    const booleans = node.op.bool_tensor;
    const rng = node.op.rng_state;
    const original = enumeration?.selected ?? booleans?.values ?? rng?.state ?? node.op.constant;
    const typed = original?.dtype;
    const array = Array.isArray(original) || Boolean(typed && original.values);
    const display = typed ? (original.value ?? str(original.values)) : array || typeof original === "number" ? str(original) : original;
    const toggle = typeof original === "boolean";
    const number = typeof original === "number";
    const row = el(controls, "div", undefined, "dash-field");
    row.dataset.input = node.id;
    addPanelLocate(row, node);
    const caption = el(row, "label", label(node));
    el(caption, "small", booleans
      ? t("真偽値配列 ", "Boolean tensor ") + brief(booleans.shape)
      : rng ? rngIdentity(rng)
      : enumeration ? enumeration.definition.type_id : kind(original));
    const field = el(row, enumeration ? "select" : number || toggle ? "input" : "textarea");
    field.id = caption.htmlFor = "dashInput" + index;
    field.disabled = !!job;
    if (rng && !supportedRng(rng)) field.readOnly = true;
    field.spellcheck = false;
    field.title = node.id;
    field.setAttribute("aria-describedby", alert.id);
    const draft = dashboardDrafts.get(node);
    if (draft && !Object.is(draft.original, original)) dashboardDrafts.delete(node);
    const saved = dashboardDrafts.get(node)?.value;
    if (enumeration) {
      field.dataset.enumId = node.id;
      fillEnumOptions(field, enumeration.definition.items, Number(saved ?? original));
    } else if (toggle) {
      field.type = "checkbox";
      field.setAttribute("role", "switch");
      field.checked = saved ?? original;
    } else {
      if (number) {
        field.type = "number";
        field.step = "any";
      } else field.rows = array ? 3 : 2;
      field.value = saved ?? display;
      if (array) field.placeholder = booleans ? "[true, false, true]" : "[1, 2, 3]";
    }
    const initial = String(display).replace(/\r\n?/g, "\n");
    const edit = () => {
      const value = toggle ? field.checked : field.value;
      const prior = dashboardDrafts.get(node);
      if (prior?.exactKey !== undefined && value === prior.value) return;
      if (value === (toggle ? original : initial)) dashboardDrafts.delete(node);
      else dashboardDrafts.set(node, { original, value });
      field.removeAttribute("aria-invalid");
      markPending();
    };
    field.oninput = e => {
      if (!e.isComposing && !activeCompositions.has(field)) edit();
    };
    // Let the document restore cancelled replacements before capturing a draft.
    field.addEventListener("compositionend", () => queueMicrotask(() => {
      if (field.isConnected && !activeCompositions.has(field)) edit();
    }));
    if (typeof node.op.constant === "number") {
      addSlider(row, node, field, label(node));
      addDial(row, node, field, label(node));
    }
    if (caseChoices.has(node)) addPanelCaseKeys(row, field, node, caseChoices.get(node), markPending);
    const read = () => {
      const draft = dashboardDrafts.get(node);
      if (draft?.exactKey !== undefined && field.value === draft.value) return draft.exactKey;
      if (rng) return rngStateValue(rng, field.value);
      if (enumeration) return Number(field.value);
      if (toggle) return field.checked;
      if (number) {
        if (!Number.isFinite(field.valueAsNumber))
          throw Error(
            t("有限の数値を入力してください。", "Enter a finite number."),
          );
        return Number(field.value);
      }
      if (field.value === initial) return original;
      if (booleans) return booleanTensorValues(booleans.shape, field.value);
      if (typed && !array) return numericLiteral(typed, field.value);
      if (!array) return field.value;
      if (isByteVector(original)) return byteVectorLiteral(field.value);
      let value;
      try {
        value = JSON.parse(field.value);
      } catch {
        /* Report the expected shape below. */
      }
      if (typed) {
        if (!Array.isArray(value) || !value.every(x => typeof x === "string"))
          throw Error(t("十進文字列の配列を入力してください", "Enter an array of decimal strings"));
        return { dtype: typed, values: value.map(x => numericLiteral(typed, x).value) };
      }
      if (!Array.isArray(value) || !value.every(Number.isFinite))
        throw Error(
          t(
            "数値の配列を入力してください。例 [1, 2]",
            "Enter a numeric array, e.g. [1, 2].",
          ),
        );
      return value;
    };
    const bounds = (typeof node.op.constant === "number" ||
      (numericKinds.includes(typed) && !array)) ? setupRange(row, node, original) : null;
    const hold = toggle ? setupHold(row, node, field) : null;
    return { node, field, read, bounds, hold };
  });
  markPending();

  const outputs = el(body, "div", undefined, "dash-outputs");
  const h = heading(outputs, t("出力", "Outputs"), displays.length);
  const status = el(
    h,
    "small",
    job
      ? runControlStatus() || t("処理中…", "Working…")
      : result?.trace
        ? t("実行完了", "Completed") +
          " · " +
          (result.ns / 1e6).toFixed(2) +
          " ms"
        : result?.valid
          ? t("検証のみ完了", "Validation only")
          : t("未実行", "Not run"),
  );
  status.id = "dashRunStatus";
  status.setAttribute("role", "status");
  if (!displays.length)
    el(
      outputs,
      "p",
      t(
        "メインに表示ノードを追加してください。",
        "Add a Display to the main graph.",
      ),
    );
  const grid = el(outputs, "div", undefined, "dash-grid");
  for (const node of displays) {
    const card = el(grid, "article", undefined, "dash-card");
    card.dataset.output = node.id;
    addPanelLocate(card, node);
    const value = result?.outputs?.[node.id];
    if (!Array.isArray(value)) {
      const name = el(card, "div", label(node), "dash-name");
      if (label(node) !== node.id) el(name, "small", node.id);
    }
    if (!result?.outputs || !Object.hasOwn(result.outputs, node.id)) {
      el(card, "span", "—", "dash-empty");
      continue;
    }
    if (Array.isArray(value)) {
      card.classList.add("dash-array");
      dashboardWave(card, value, label(node), node);
      addXY(card, node, result.outputs, displays, label);
      const details = el(card, "details");
      el(details, "summary", t("配列の値", "Array values"));
      el(details, "pre", str(value));
    } else {
      const source = project.graph.nodes.find(n => n.id === node.inputs?.[0])?.op.enum_select;
      const out = el(
        card,
        "output",
        source && value?.type_id === source.definition.type_id
          ? enumCaption(source.definition.items, value.id)
          : typeof value === "string" ? value || '""' : brief(value),
      );
      if (typeof value === "boolean")
        out.className = value ? "dash-on" : "dash-off";
      if (typeof value === "string") out.className = "dash-text";
      if (Number.isFinite(value)) addGauge(card, node, value, out, label(node));
      if (isByteVector(value) || Array.isArray(value?.bytes)) addImageButton(card, node, value, label(node));
      if (Array.isArray(value?.shape) && value.shape.length === 2)
        addTableButton(card, node, value, label(node));
    }
  }
  body.panelOwner = project;
  if (!inputs.length && !displays.length)
    el(body, "p", t("空白を右クリックして制御器や表示器を配置", "Right-click a blank area to place a control or indicator"), "panelEmpty");
  addPanelTabs(toolbar, body, controls, outputs);
}

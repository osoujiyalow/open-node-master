// Keep the selection and graph untouched until the user confirms the feedback edge.
function openLoopWrap(kind, region = selected) {
  if (composing || drag || document.querySelector("dialog[open]")) return;
  const isFor = kind === "for_loop";
  if (!isFor && kind !== "while_loop") return;
  let plan;
  try {
    plan = loopWrapPlan(region);
  } catch (error) {
    fail(error.message);
    return;
  }
  const original = project, graph = current(), before = str(project);
  const selection = new Set(selected);
  const byId = new Map(nodes().map(n => [n.id, n]));
  const dialog = el(document.body, "dialog");
  dialog.id = "loopWrapDialog";
  dialog.setAttribute("aria-labelledby", "loopWrapTitle");
  dialog.setAttribute("aria-describedby", "loopWrapIntro");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", isFor
    ? t("選択した処理を For ループで囲む", "Wrap selection in a For loop")
    : t("選択した処理を While ループで囲む", "Wrap selection in a While loop")).id = "loopWrapTitle";
  el(dialog, "p", t(
    "最初の反復では初期値を使います。次の反復からは、下の出力を前回値として使います。ループの外には最後の値を1つ返します。",
    "The first iteration uses the initial value. Each later iteration uses the previous output. The loop returns one final value."
  )).id = "loopWrapIntro";

  function caption(id) {
    const n = byId.get(id);
    const labels = n?.label?.split(" / ");
    const label = labels?.length === 2 ? t(...labels) : n?.label;
    const value = typeof n?.op.constant === "number" ? brief(n.op.constant) : "";
    return [id, label, value].filter(Boolean).join(" · ");
  }
  const choices = [];
  function pick(id, text, candidates, missing) {
    const row = el(dialog, "div", undefined, "wrapField");
    const label = el(row, "label", text);
    const select = el(row, "select");
    label.htmlFor = select.id = id;
    select.required = true;
    if (candidates.length !== 1)
      select.add(new Option(candidates.length ? t("選択してください", "Choose a node") : missing, ""));
    for (const candidate of candidates)
      select.add(new Option(caption(candidate), candidate));
    select.setAttribute("aria-describedby", "loopWrapError");
    choices.push({ select, candidates, text, missing });
    return select;
  }
  const state = pick("loopWrapState", t("初期値の入力", "Initial value"), plan.states,
    t("初期値に使える数値入力がありません。", "No numeric input is available for the initial value."));
  const summary = el(dialog, "dl");
  el(summary, "dt", t("次回値・最終出力", "Next and final value"));
  el(summary, "dd", caption(plan.output)).id = "loopWrapOutput";
  el(summary, "dt", t("全反復で共通の入力", "Inputs shared across iterations"));
  const extras = el(summary, "dd");
  showWrappedControls(summary, region);
  extras.id = "loopWrapExtras";
  extras.setAttribute("aria-live", "polite");
  function updateExtras() {
    const shared = plan.inputs.filter(id => id !== state.value);
    extras.textContent = !state.value
      ? t("初期値を選ぶと表示されます。", "Choose an initial value to see shared inputs.")
      : shared.length ? shared.map(caption).join(" / ") : t("なし", "None");
  }
  state.onchange = updateExtras;
  updateExtras();
  let count, direct, iterations, history, stop, limit;
  if (isFor) {
    const toggle = el(dialog, "label", undefined, "wrapCountMode");
    direct = el(toggle, "input");
    direct.id = "loopWrapDirect";
    direct.type = "checkbox";
    direct.checked = direct.disabled = !plan.counts.length;
    toggle.append(t("回数を指定して数値ノードを追加", "Enter a count and add a numeric node"));
    count = pick("loopWrapCount", t("反復回数の入力", "Iteration count"), plan.counts,
      t("回数を指定してください。", "Enter an iteration count."));
    const row = el(dialog, "div", undefined, "wrapField");
    const label = el(row, "label", t("反復回数", "Iteration count"));
    iterations = el(row, "input");
    label.htmlFor = iterations.id = "loopWrapIterations";
    iterations.inputMode = "numeric";
    iterations.required = true;
    iterations.setAttribute("aria-describedby", "loopWrapError");
    function updateCount() {
      count.disabled = count.parentElement.hidden = direct.checked;
      iterations.disabled = row.hidden = !direct.checked;
      count.removeAttribute("aria-invalid");
      iterations.removeAttribute("aria-invalid");
    }
    direct.onchange = updateCount;
    updateCount();
    el(dialog, "p", t("回数は 0～100000 の整数です。0 回なら初期値を返します。",
      "Use an integer count from 0 to 100,000. Zero iterations return the initial value."));
    if (!scope) {
      const show = el(dialog, "label", undefined, "wrapCountMode");
      history = el(show, "input");
      history.id = "loopWrapHistory";
      history.type = "checkbox";
      show.append(t("反復ごとの値を配列で表示", "Display values by iteration as an array"));
    }
  } else {
    stop = pick("loopWrapStop", t("真なら停止", "Stop if true"), plan.stops,
      t("選択範囲に停止条件となる真偽値ノードが必要です。", "Include a boolean stop condition in the selection."));
    const row = el(dialog, "div", undefined, "wrapField");
    const label = el(row, "label", t("反復上限 (1～100000)", "Iteration limit (1–100,000)"));
    limit = el(row, "input");
    label.htmlFor = limit.id = "loopWrapLimit";
    limit.inputMode = "numeric";
    limit.required = true;
    limit.value = "100";
    limit.setAttribute("aria-describedby", "loopWrapError");
  }
  const alert = el(dialog, "div");
  alert.id = "loopWrapError";
  alert.setAttribute("role", "alert");
  function invalid(message, field) {
    alert.textContent = message;
    if (field) {
      field.setAttribute("aria-invalid", "true");
      field.focus();
    }
  }
  dialog.oninput = e => {
    e.target.removeAttribute("aria-invalid");
    alert.textContent = "";
  };
  const decimal = field => field.value.replace(/[０-９]/g, c => String(c.charCodeAt(0) - 0xff10));
  const actions = el(dialog, "div", undefined, "wrapActions");
  button(actions, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  }).id = "loopWrapCancel";
  button(actions, t("ループを作成", "Create loop"), () => {
    if (composing || !dialog.open) return;
    if (project !== original || current() !== graph || selection.size !== selected.size ||
        [...selection].some(id => !selected.has(id)) || str(project) !== before) {
      invalid(t("グラフまたは選択範囲が変わりました。閉じて選択し直してください。",
        "The graph or selection changed. Close this dialog and select the nodes again."));
      return;
    }
    for (const {select, candidates, text, missing} of choices) {
      if (select === count && direct.checked) continue;
      if (!candidates.includes(select.value)) {
        invalid(candidates.length ? t(text + "を選択してください。", "Choose a node for " + text + ".") : missing, select);
        return;
      }
    }
    let entered;
    if (direct?.checked) {
      const raw = decimal(iterations);
      if (!/^[0-9]+$/.test(raw) || Number(raw) > 100000) {
        invalid(t("反復回数は 0～100000 の整数で指定してください。",
          "Enter an integer count from 0 to 100,000."), iterations);
        return;
      }
      entered = Number(raw);
    }
    const rawLimit = limit && decimal(limit);
    const maximum = limit ? Number(rawLimit) : undefined;
    if (limit && (!/^[0-9]+$/.test(rawLimit) || maximum < 1 || maximum > 100000)) {
      invalid(t("反復上限は 1～100000 の整数で指定してください。",
        "Enter an integer limit from 1 to 100,000."), limit);
      return;
    }
    try {
      const applied = wrapLoopSelection(kind, {
        history:history?.checked,
        state: state.value, count: count?.value, iterations: entered, stop: stop?.value, limit: maximum,
      }, region);
      if (applied) dialog.close();
      else invalid(t("ループを作成できませんでした。", "Could not create the loop."));
    } catch (error) {
      invalid(error.message);
    }
  }, "primary").id = "loopWrapApply";
  dialog.showModal();
  const empty = choices.find(({select}) => !select.disabled && !select.value);
  (empty?.select ?? (direct?.checked ? iterations : state)).focus();
}

function showWrappedControls(list, region) {
  if (scope) return;
  const controls = nodes().filter(n => region.has(n.id) && op(n) === "constant");
  if (!controls.length) return;
  el(list, "dt", t("枠内へ移り、操作パネルから外れる入力", "Inputs moving off the front panel") +
    " (" + controls.length + ")");
  el(list, "dd", controls.map(n => n.id).join(" · "), "wrappedControls");
}

function openSequenceWrap(region = selected) {
  if (composing || drag || wire || job || dbg.worker || document.querySelector("dialog[open]")) return;
  const chosen = new Set(region), previous = new Set(selected);
  let plan;
  try {
    plan = regionWrapPlan(chosen, "sequence");
  } catch (error) {
    fail(error.message);
    return;
  }
  const owner = project, parent = current(), before = str(project);
  const dialog = el(document.body, "dialog");
  dialog.id = "sequenceWrapDialog";
  dialog.setAttribute("aria-labelledby", "sequenceWrapTitle");
  dialog.setAttribute("aria-describedby", "sequenceWrapIntro");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", t("順次領域で囲む", "Wrap in a sequence")).id = "sequenceWrapTitle";
  el(dialog, "p", t("囲んだ処理を手順 1 にまとめます。入力を一度だけ受け取り、結果を元の接続先に渡します。",
    "Move the enclosed operations into step 1. Run the step once and send its result to the original destinations."))
    .id = "sequenceWrapIntro";
  const list = el(dialog, "dl");
  for (const [label, id] of [[t("入力元", "Input source"), plan.inputs[0]], [t("出力", "Output"), plan.output]]) {
    el(list, "dt", label);
    el(list, "dd", id);
  }
  showWrappedControls(list, chosen);
  const alert = el(dialog, "div");
  alert.setAttribute("role", "alert");
  alert.id = "sequenceWrapError";
  const actions = el(dialog, "div", undefined, "wrapActions");
  const cancel = button(actions, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  });
  cancel.id = "sequenceWrapCancel";
  button(actions, t("順次領域を作成", "Create sequence"), () => {
    if (composing || !dialog.open || job || dbg.worker || drag || wire) return;
    if (owner !== project || current() !== parent || str(project) !== before ||
        previous.size !== selected.size || [...previous].some(id => !selected.has(id))) {
      alert.textContent = t("グラフまたは選択が変わりました。選択し直してください。",
        "The graph or selection changed. Select the nodes again.");
      return;
    }
    try {
      if (wrapSequenceSelection(chosen)) {
        dialog.close();
        $("nodes").querySelector(".inlineSequence .sequenceExpand")?.focus({preventScroll:true});
      } else alert.textContent = $("report").textContent;
    } catch (error) {
      alert.textContent = error.message;
    }
  }, "primary").id = "sequenceWrapApply";
  dialog.showModal();
  cancel.focus();
}

function openBranchWrap(region = selected) {
  if (composing || drag || wire || job || dbg.worker || document.querySelector("dialog[open]")) return;
  const chosen = new Set(region), previous = new Set(selected);
  let plan;
  try {
    plan = regionWrapPlan(chosen, "branch");
  } catch (error) {
    fail(error.message);
    return;
  }
  const owner = project, parent = current(), before = str(project);
  const dialog = el(document.body, "dialog");
  dialog.id = "branchWrapDialog";
  dialog.setAttribute("aria-labelledby", "branchWrapTitle");
  dialog.setAttribute("aria-describedby", "branchWrapIntro");
  let busy = false;
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing || busy) e.preventDefault(); };
  el(dialog, "h2", t("ケース分岐で囲む", "Wrap in a case structure")).id = "branchWrapTitle";
  el(dialog, "p", t("条件が真のとき、または文字列が一致したときだけ、囲んだ処理を実行します。",
    "Run the enclosed operations only when the selector is true or matches the text key."))
    .id = "branchWrapIntro";
  function field(id, caption, tag = "select") {
    const row = el(dialog, "div", undefined, "wrapField");
    el(row, "label", caption).htmlFor = id;
    const control = el(row, tag);
    control.id = id;
    control.setAttribute("aria-describedby", "branchWrapError");
    return control;
  }
  const selector = field("branchWrapSelector", t("条件に使う端子", "Selector"));
  selector.add(new Option(t("真偽値または文字列を選択", "Choose a Boolean or text source"), ""));
  for (const [id, ty] of plan.selectors) {
    const name = ty === "bool" ? t("真偽値", "Boolean") : t("文字列", "Text");
    selector.add(new Option(id + " · " + name, id));
  }
  const key = field("branchWrapKey", t("一致させる文字列", "Text to match"), "textarea");
  key.rows = 1;
  key.spellcheck = false;
  key.placeholder = t("空文字", "Empty string");
  el(key.parentElement, "small", t("空白と改行を区別します。空欄は空文字に一致します。",
    "Spaces and line breaks count. A blank key matches an empty string."));
  // A textarea normalizes CRLF to LF. An existing string can be used
  // verbatim, including carriage returns, without a textarea round trip.
  const copy = el(key.parentElement, "label", undefined, "wrapLiteral");
  const exact = el(copy, "input");
  exact.type = "checkbox";
  exact.id = "branchWrapLiteral";
  const literal = el(copy, "span");
  const constant = () => node(selector.value)?.op.constant;
  key.parentElement.hidden = true;
  selector.onchange = () => {
    key.parentElement.hidden = plan.selectors.get(selector.value) !== "text";
    exact.checked = key.disabled = false;
    copy.hidden = typeof constant() !== "string";
    literal.textContent = copy.hidden ? "" : t("定数の値をそのまま使用 · ", "Use exact constant · ") + str(constant());
  };
  exact.onchange = () => { key.disabled = exact.checked; };
  const fallback = field("branchWrapFallback", t("それ以外のときに返す入力", "Input to return otherwise"));
  fallback.add(new Option(t("出力と同じ型の入力を選択", "Choose a matching input"), ""));
  for (const id of plan.fallbacks) fallback.add(new Option(id, id));
  const list = el(dialog, "dl");
  el(list, "dt", t("元の接続を引き継ぐ出力", "Output keeping its connections"));
  el(list, "dd", plan.output);
  showWrappedControls(list, chosen);
  const alert = el(dialog, "div");
  alert.setAttribute("role", "alert");
  alert.id = "branchWrapError";
  const actions = el(dialog, "div", undefined, "wrapActions");
  const cancel = button(actions, t("取消", "Cancel"), () => {
    if (!composing && !busy) dialog.close();
  });
  cancel.id = "branchWrapCancel";
  function currentTarget() {
    return dialog.open && !job && !dbg.worker && !drag && !wire && !composing &&
      owner === project && current() === parent && str(project) === before &&
      previous.size === selected.size && [...previous].every(id => selected.has(id));
  }
  function lock(value) {
    busy = value;
    dialog.setAttribute("aria-busy", String(value));
    for (const field of [selector, exact, fallback, cancel, apply]) field.disabled = value;
    key.disabled = value || exact.checked;
  }
  const apply = button(actions, t("ケース分岐を作成", "Create case structure"), async () => {
    if (composing || busy || !dialog.open) return;
    alert.textContent = "";
    if (!currentTarget()) {
      alert.textContent = t("編集対象が変わりました。選択し直してください。",
        "The diagram changed. Select the nodes again.");
      return;
    }
    if (!selector.value || !fallback.value) {
      alert.textContent = t("条件と既定の入力を選択してください。", "Choose a selector and a fallback input.");
      (!selector.value ? selector : fallback).focus();
      return;
    }
    lock(true);
    try {
      await wrapBranchSelection(chosen, {
        selector:selector.value, fallback:fallback.value, key:exact.checked ? constant() : key.value,
      }, before, currentTarget);
      dialog.close();
      $("nodes").querySelector(".inlineBranch .branchExpand")?.focus({preventScroll:true});
    } catch (error) {
      alert.textContent = error.message;
    } finally {
      lock(false);
    }
  }, "primary");
  apply.id = "branchWrapApply";
  dialog.showModal();
  selector.focus();
}

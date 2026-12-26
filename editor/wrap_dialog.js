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

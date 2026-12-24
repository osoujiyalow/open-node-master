function openCollection(n, source = null) {
  if (composing || drag || scope || document.querySelector("dialog[open]") ||
      $("caseFrame") || !$("dashboard").hidden || !n?.op?.for_loop || node(n.id) !== n) return;
  const card = [...$("nodes").children].find(item => item.dataset.id === n.id);
  if (!card) return;
  let plan;
  try {
    plan = collectionChoices(n);
  } catch (error) {
    fail(error.message);
    return;
  }
  const body = lookup(n.op.for_loop.body);
  if (!body) return fail(t("ループ本体が見つかりません。", "Missing loop body."));
  const original = project, before = str(project), selection = new Set(selected);
  const exported = new Set(body.exports || []);
  const children = new Map(body.graph.nodes.map(child => [child.id, child]));
  const values = plan.values.filter(id => !plan.shared || id === body.output || exported.has(id));
  // A selected terminal must never fall back to the main output when
  // its source disappeared or became ineligible before the click.
  if (source && (job || dbg.worker || wire || plan.shared || !canEditInnerLoop(n, body) ||
      children.get(source.id) !== source || !values.includes(source.id))) return;
  const accepts = plan.accepts.filter(id => !plan.shared || exported.has(id));

  const dialog = el(document.body, "dialog");
  dialog.id = "collectionDialog";
  dialog.setAttribute("aria-labelledby", "collectionTitle");
  dialog.setAttribute("aria-describedby", "collectionIntro collectionDisclosure");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", t("For ループの値を収集", "Collect values from a For loop")).id = "collectionTitle";
  el(dialog, "p", n.id + " · " + t(
    "全反復または条件が真になった反復の値を順に表示します。f64 は数値配列、整数と f32 は同じ型のベクトル、真偽値は1次元の真偽値配列になります。",
    "Collect in order from every iteration or when a condition is true. f64 produces a number array. Integers and f32 produce a vector of the same type. Booleans produce a rank-1 boolean tensor."
  )).id = "collectionIntro";

  function picker(id, caption, ids, initial) {
    const label = el(dialog, "label", caption);
    const select = el(dialog, "select");
    label.htmlFor = select.id = id;
    select.required = true;
    select.setAttribute("aria-describedby", "collectionError");
    if (!initial || !ids.includes(initial))
      select.add(new Option(t("選択してください", "Choose a node"), ""));
    for (const key of ids) {
      const child = children.get(key);
      const labels = child?.label?.split(" / ");
      const text = labels?.length === 2 ? t(...labels) : child?.label;
      const role = key === body.output ? t("主出力", "Main output")
        : exported.has(key) ? t("追加出力", "Export") : t("内部ノード", "Internal node");
      select.add(new Option([key, text, role].filter(Boolean).join(" · "), key));
    }
    select.value = ids.includes(initial) ? initial : "";
    return select;
  }
  const value = picker("collectionValue", t("収集する値", "Value to collect"), values, source ? source.id : body.output);
  const allLabel = el(dialog, "label");
  const all = el(allLabel, "input");
  all.type = "checkbox";
  all.id = "collectionAll";
  all.disabled = plan.shared;
  allLabel.append(t("すべての反復を収集", "Collect every iteration"));
  const accept = picker("collectionAccept", t("収集条件 (真偽値)", "Accept if true"), accepts, "");
  const notice = el(dialog, "p");
  notice.id = "collectionDisclosure";
  notice.setAttribute("aria-live", "polite");
  const error = el(dialog, "div");
  error.id = "collectionError";
  error.setAttribute("role", "alert");

  function refresh() {
    value.removeAttribute("aria-invalid");
    accept.removeAttribute("aria-invalid");
    error.textContent = "";
    accept.disabled = all.checked;
    const added = [...new Set([value.value, all.checked ? null : accept.value])].filter(id => id && id !== body.output && !exported.has(id));
    if (plan.shared)
      notice.textContent = t("共有本体のため、主出力と既存の追加出力だけを使えます。",
        "This loop body is shared. Only the main output and existing exports are available.");
    else if (added.length)
      notice.textContent = t(
        added.join("、") + " をループ本体の追加出力としてプロジェクト内に公開します。外部には送信しません。",
        "The following nodes will become additional outputs within this project only. Nothing is sent externally. " + added.join(", "));
    else
      notice.textContent = t("内部ノードを選ぶと、適用時にプロジェクト内で本体の追加出力として公開します。",
        "Choosing an internal node adds it to the loop body’s outputs within this project when you apply.");
    if (all.checked && !plan.shared)
      notice.textContent += t(" 毎回採用するために公開済みの真定数を使い、なければ追加します。",
        " An exported true constant is reused or added to accept every iteration.");
    if (!values.length || (!all.checked && !accepts.length))
      error.textContent = t("本体に収集する値と真偽値の条件が必要です。",
        "The body must provide a value and a boolean condition.");
  }
  all.onchange = value.onchange = accept.onchange = refresh;
  refresh();
  const actions = el(dialog, "div", undefined, "collectionActions");
  button(actions, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  }).id = "collectionCancel";
  button(actions, t("収集結果を表示", "Show collection"), () => {
    if (composing || drag || !dialog.open) return;
    if ((source && (job || dbg.worker || wire || !canEditInnerLoop(n, body) ||
        !body.graph.nodes.includes(source))) || scope || project !== original || node(n.id) !== n || card.parentNode !== $("nodes") ||
        lookup(n.op.for_loop?.body) !== body || selection.size !== selected.size ||
        [...selection].some(id => !selected.has(id)) || str(project) !== before) {
      error.textContent = t("画面または選択が変わりました。閉じて For ループを選び直してください。",
        "The graph or selection changed. Close this dialog and select the For loop again.");
      return;
    }
    if (all.checked && !plan.shared)
      notice.textContent += t(" 毎回採用するために公開済みの真定数を使い、なければ追加します。",
        " An exported true constant is reused or added to accept every iteration.");
    if (!values.length || (!all.checked && !accepts.length)) return refresh();
    const invalid = !values.includes(value.value) ? value : !all.checked && !accepts.includes(accept.value) ? accept : null;
    if (invalid) {
      error.textContent = t("収集する値と条件を選択してください。", "Choose a value and a condition.");
      invalid.setAttribute("aria-invalid", "true");
      invalid.focus();
      return;
    }
    try {
      showCollection(n, value.value, all.checked ? null : accept.value, all.checked);
      dialog.close();
    } catch (e) {
      error.textContent = e.message;
    }
  }, "primary").id = "collectionApply";
  dialog.showModal();
  (value.value ? (!accepts.length && !all.disabled ? all : accept) : value).focus();
}

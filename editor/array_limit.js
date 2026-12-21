function openArrayLimit(n) {
  if (composing || drag || document.querySelector("dialog[open]") || $("caseFrame") ||
      !$("dashboard").hidden || !n || node(n.id) !== n) return;
  const owner = current(), original = project, before = str(project);
  const selection = new Set(selected);
  const card = [...$("nodes").children].find(item => item.dataset.id === n.id);
  if (!card) return;

  const dialog = el(document.body, "dialog");
  dialog.id = "arrayLimitDialog";
  dialog.setAttribute("aria-labelledby", "arrayLimitTitle");
  dialog.setAttribute("aria-describedby", "arrayLimitIntro");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", t("上限を指定して配列を積算", "Sum an array with an iteration limit")).id = "arrayLimitTitle";
  const labels = n.label?.split(" / ");
  const label = labels?.length === 2 ? t(...labels) : n.label;
  el(dialog, "div", [n.id, label].filter(Boolean).join(" · ")).id = "arrayLimitSource";
  el(dialog, "p", t(
    "先頭から指定した個数までを For ループで合計します。要素数が上限より少なければ全要素を使います。上限が 0 の場合や空配列の合計は 0 です。",
    "The For loop sums up to this many elements from the start of the array. A shorter array uses all its elements. A zero limit or an empty array gives a sum of zero."
  )).id = "arrayLimitIntro";

  const caption = el(dialog, "label", t("反復上限 (0～100000)", "Iteration limit (0–100,000)"));
  const input = el(dialog, "input");
  caption.htmlFor = input.id = "arrayLimitValue";
  input.inputMode = "numeric";
  input.autocomplete = "off";
  input.required = true;
  input.setAttribute("aria-describedby", "arrayLimitError");
  const alert = el(dialog, "div");
  alert.id = "arrayLimitError";
  alert.setAttribute("role", "alert");
  input.oninput = () => {
    alert.textContent = "";
    input.removeAttribute("aria-invalid");
  };

  const actions = el(dialog, "div", undefined, "arrayLimitActions");
  button(actions, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  }).id = "arrayLimitCancel";
  button(actions, t("ループを作成", "Create loop"), () => {
    if (composing || !dialog.open) return;
    if (current() !== owner || project !== original || node(n.id) !== n ||
        card.parentNode !== $("nodes") || selection.size !== selected.size ||
        [...selection].some(id => !selected.has(id)) || str(project) !== before) {
      alert.textContent = t("画面または選択が変わりました。閉じて配列を選び直してください。",
        "The view or selection changed. Close this dialog and select the array again.");
      return;
    }
    const limit = Number(input.value);
    if (!/^[0-9]+$/.test(input.value) || limit > 100000) {
      alert.textContent = t("上限は 0～100000 の整数で指定してください。",
        "Enter an integer from 0 to 100,000.");
      input.setAttribute("aria-invalid", "true");
      input.focus();
      return;
    }
    try {
      addArraySumLoop(n.id, limit);
      dialog.close();
    } catch (error) {
      alert.textContent = error.message;
    }
  }, "primary").id = "arrayLimitApply";
  dialog.showModal();
  input.focus();
}

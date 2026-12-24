// Check ownership once per diagram, then recheck on both open and apply.
function loopConstantEditor(n, body) {
  const owner = project;
  function unique(list) {
    return new Set(list.map(item => item.id)).size === list.length;
  }
  function editable() {
    return !scope && project === owner && loopExpanded(n) && node(n.id) === n &&
      ["for_loop", "while_loop"].includes(op(n)) && frameTarget(n, 0) === body &&
      defs().filter(d => same(d, body)).length === 1 && loopBodyUses(body) === 1 &&
      unique(nodes()) && unique(body.graph.nodes);
  }
  if (!body || !editable()) return () => {};

  return (stage, b, child) => {
    if (op(child) !== "constant") return;
    const original = child.op.constant;
    const typed = typeof original?.value === "string" && numericKinds.includes(original.dtype);
    const bool = typeof original === "boolean";
    if (!bool && !typed && !Number.isFinite(original)) return;
    const initial = typed ? original.value : str(original);
    const dtype = typed ? original.dtype : bool ? "bool" : "f64";
    const id = child.id;
    const edit = el(stage, "button", "✎", "loopConstantEdit");
    edit.type = "button";
    edit.disabled = !!wire;
    edit.dataset.bodyId = id;
    edit.title = t("定数を編集", "Edit constant") + " · " + id + " · " + dtype;
    edit.setAttribute("aria-label", edit.title);
    edit.setAttribute("aria-haspopup", "dialog");
    edit.style.left = (parseFloat(b.style.left) + parseFloat(b.style.width) - 18) + "px";
    edit.style.top = (parseFloat(b.style.top) - 3) + "px";
    b.classList.add("loopEditableConstant");
    edit.onpointerdown = edit.ondblclick = e => e.stopPropagation();
    edit.ondrop = edit.oncontextmenu = e => {
      e.stopPropagation();
      e.preventDefault();
    };
    function valid() {
      return !wire && !drag && edit.isConnected && b.isConnected && !$("caseFrame") &&
        $("dashboard").hidden && editable() && child.id === id && body.graph.nodes.includes(child) &&
        op(child) === "constant" && Object.is(child.op.constant, original) &&
        (!typed || (original.dtype === dtype && original.value === initial));
    }
    edit.onclick = e => {
      e.stopPropagation();
      if (composing || e.defaultPrevented || document.querySelector("dialog[open]") || !valid()) return;
      const before = str(project);
      const dialog = el(document.body, "dialog");
      dialog.id = "loopConstantDialog";
      dialog.setAttribute("aria-labelledby", "loopConstantTitle");
      dialog.onclose = () => dialog.remove();
      dialog.oncancel = event => { if (composing) event.preventDefault(); };
      el(dialog, "h2", t("ループ内の定数を編集", "Edit loop constant")).id = "loopConstantTitle";
      el(dialog, "p", n.id + " › " + id).id = "loopConstantSource";
      const label = el(dialog, "label", t("値", "Value") + " · " + dtype);
      const input = el(dialog, bool ? "select" : "input");
      if (bool) {
        el(input, "option", t("真", "True")).value = "true";
        el(input, "option", t("偽", "False")).value = "false";
      }
      label.htmlFor = input.id = "loopConstantValue";
      input.value = initial;
      input.autocomplete = "off";
      input.required = true;
      const alert = el(dialog, "div");
      alert.id = "loopConstantError";
      alert.setAttribute("role", "alert");
      input.setAttribute("aria-describedby", alert.id);
      input.oninput = () => {
        input.removeAttribute("aria-invalid");
        alert.textContent = "";
      };
      const actions = el(dialog, "div", undefined, "loopConstantActions");
      button(actions, t("取消", "Cancel"), () => {
        if (!composing) dialog.close();
      }).id = "loopConstantCancel";
      const apply = button(actions, t("適用", "Apply"), () => {
        if (composing || !dialog.open) return;
        if (!valid() || str(project) !== before) {
          alert.textContent = t("編集対象が変わりました。閉じて定数を選び直してください。",
            "The target changed. Close this dialog and select the constant again.");
          return;
        }
        try {
          let value;
          if (bool) {
            if (!["true", "false"].includes(input.value))
              throw Error(t("真または偽を選んでください。", "Select True or False."));
            value = input.value === "true";
          } else {
            const literal = numericLiteral(dtype, input.value);
            value = typed ? {...original, value: literal.value} : Number(literal.value);
          }
          if (typed ? value.value !== initial : !Object.is(original, value)) {
            // Only one literal changes. Measure its exact serialized byte delta.
            const bytes = text => new TextEncoder().encode(text).length;
            if (bytes(before) - bytes(str(original)) + bytes(str(value)) >= 8 * 1024 * 1024)
              throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
            change(() => { child.op.constant = value; });
          }
          dialog.close();
        } catch (error) {
          alert.textContent = error.message;
          input.setAttribute("aria-invalid", "true");
          input.focus();
        }
      }, "primary");
      apply.id = "loopConstantApply";
      if (!bool) input.onkeydown = event => {
        if (event.key !== "Enter" || event.isComposing || composing || event.keyCode === 229) return;
        event.preventDefault();
        apply.click();
      };
      dialog.showModal();
      input.focus();
      if (!bool) input.select();
    };
  };
}

// Check ownership once per diagram, then recheck on both open and apply.
function regionConstantEditor(n, body) {
  const branch = isBranch(op(n));
  const sequence = n.op.sequence;
  const preview = sequence && sequenceViews.get(n);
  const step = preview?.step;
  const owner = project, parent = current();
  function stillDisplayed() {
    if (branch) return branchNavigationTarget(n) === body;
    return sequence && n.op.sequence === sequence && preview?.detail &&
      sequenceViews.get(n) === preview && preview.step === step &&
      uniqueBranchTarget(preview.detail) === body && frameTarget(n, step) === body;
  }
  function editable() {
    if (project !== owner || current() !== parent || !loopExpanded(n)) return false;
    if (!branch && !sequence) return ownsLoopBody(n, body);
    return !job && !dbg.worker && stillDisplayed() && exclusivelyOwnsRegion(n, body);
  }

  return (stage, b, child) => {
    if (op(child) !== "constant") return;
    const original = child.op.constant;
    const typed = typeof original?.value === "string" && numericKinds.includes(original.dtype);
    const bool = typeof original === "boolean";
    const text = typeof original === "string";
    const array = Array.isArray(original) && original.length <= 1_000_000 && original.every(Number.isFinite);
    if (!array && !text && !bool && !typed && !Number.isFinite(original)) return;
    // Textareas silently normalize CR and CRLF. Show those literals as JSON.
    const escaped = text && original.includes("\r");
    const initial = typed ? original.value : null;
    const dtype = typed ? original.dtype : bool ? "bool" : text ? "text" : array ? "array" : "f64";
    const id = child.id;
    const edit = el(stage, "button", "✎", "loopConstantEdit");
    edit.type = "button";
    edit.disabled = !!wire || !!((branch || sequence) && (job || dbg.worker));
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
        diagramActive() && editable() && child.id === id && body.graph.nodes.includes(child) &&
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
      const title = branch ? t("分岐内の定数を編集", "Edit branch constant") :
        !sequence ? t("ループ内の定数を編集", "Edit loop constant") :
        step === "cleanup" ? t("後始末の定数を編集", "Edit cleanup constant") :
        t("手順内の定数を編集", "Edit step constant");
      el(dialog, "h2", title).id = "loopConstantTitle";
      const path = scope ? parent.id + " @" + parent.version + " › " : "";
      const region = branch || sequence ? body.id + " @" + body.version + " › " : "";
      el(dialog, "p", path + n.id + " › " + region + id).id = "loopConstantSource";
      const label = el(dialog, "label", t("値", "Value") + " · " + dtype);
      const input = el(dialog, bool ? "select" : text || array ? "textarea" : "input");
      if (bool) {
        el(input, "option", t("真", "True")).value = "true";
        el(input, "option", t("偽", "False")).value = "false";
      }
      label.htmlFor = input.id = "loopConstantValue";
      input.value = typed ? initial : text && !escaped ? original : str(original);
      input.autocomplete = "off";
      input.required = !text;
      if (text || array) input.rows = 5;
      if (escaped) {
        const hint = el(dialog, "p", t(
          '改行を保持するため JSON 形式で表示します。引用符を残し、改行は \\r や \\n と入力してください。',
          'Shown as JSON to preserve line endings. Keep the quotes and use \\r or \\n for line breaks.'));
        hint.id = "loopTextHint";
      } else if (array) {
        const hint = el(dialog, "p", t(
          "数値の一次元配列を JSON で入力してください。例 [1, -0.0, 2.5] または []",
          "Enter a JSON array of numbers, such as [1, -0.0, 2.5] or []."));
        hint.id = "loopArrayHint";
      }
      const alert = el(dialog, "div");
      alert.id = "loopConstantError";
      alert.setAttribute("role", "alert");
      input.setAttribute("aria-describedby", (escaped ? "loopTextHint " : array ? "loopArrayHint " : "") + alert.id);
      input.oninput = () => {
        input.removeAttribute("aria-invalid");
        alert.textContent = "";
      };
      const actions = el(dialog, "div", undefined, "loopConstantActions");
      button(actions, t("取消", "Cancel"), () => {
        if (!composing) dialog.close();
      }).id = "loopConstantCancel";
      const apply = button(actions, t("適用", "Apply"), async () => {
        if (composing || !dialog.open || apply.disabled) return;
        if (!valid() || str(project) !== before) {
          alert.textContent = t("編集対象が変わりました。閉じて定数を選び直してください。",
            "The target changed. Close this dialog and select the constant again.");
          return;
        }
        try {
          let value;
          if (array) {
            const raw = input.value;
            if (raw.length > 8 * 1024 * 1024)
              throw Error(t("入力は 8 MiB までです。", "Input is limited to 8 MiB."));
            try {
              value = JSON.parse(raw);
              if (!Array.isArray(value) || !value.every(Number.isFinite)) throw Error();
            } catch {
              throw Error(t("有限の数値だけを含む一次元の JSON 配列を入力してください。",
                "Enter a one-dimensional JSON array of finite numbers."));
            }
            if (value.length > 1_000_000)
              throw Error(t("配列は最大100万要素です。", "Arrays are limited to 1,000,000 elements."));
            if (value.length === original.length && value.every((x, i) => Object.is(x, original[i])))
              value = original;
          } else if (text) {
            value = input.value;
            if (escaped) {
              try {
                value = JSON.parse(input.value);
                if (typeof value !== "string") throw Error();
              } catch {
                throw Error(t("引用符で囲んだ JSON 文字列を入力してください。",
                  "Enter a quoted JSON string."));
              }
            }
            if (/[\uD800-\uDFFF]/u.test(value))
              throw Error(t("無効な Unicode 文字を修正してください。", "Correct the invalid Unicode text."));
          } else if (bool) {
            if (!["true", "false"].includes(input.value))
              throw Error(t("真または偽を選んでください。", "Select True or False."));
            value = input.value === "true";
          } else {
            const literal = numericLiteral(dtype, input.value);
            value = typed ? {...original, value: literal.value} : Number(literal.value);
          }
          if (typed ? value.value !== initial : !Object.is(original, value)) {
            // Only one literal changes. Measure its exact serialized byte delta.
            const bytes = json => new TextEncoder().encode(json).length;
            if (bytes(before) - bytes(str(original)) + bytes(str(value)) >= 8 * 1024 * 1024)
              throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
            if (array) {
              // Rust may encode integral f64 elements with an extra ".0".
              // Check the detached draft with the actual save encoder.
              const candidate = clone(project);
              const graph = candidate.subgraphs[defs().indexOf(body)].graph;
              graph.nodes[body.graph.nodes.indexOf(child)].op.constant = value;
              const controller = new AbortController();
              const cancel = () => controller.abort();
              dialog.addEventListener("close", cancel, {once:true});
              input.disabled = apply.disabled = true;
              try {
                await requestDocument(new TextEncoder().encode(str(candidate)).buffer,
                  null, controller.signal);
              } finally {
                dialog.removeEventListener("close", cancel);
                input.disabled = apply.disabled = false;
              }
              if (!dialog.open || composing) return;
              if (!valid() || str(project) !== before)
                throw Error(t("編集対象が変わりました。", "The target changed."));
            }
            const view = stage.closest(".branchStage");
            const scroll = view && [view.scrollLeft, view.scrollTop];
            change(() => { child.op.constant = value; });
            if (scroll && loopExpanded(n) && stillDisplayed()) {
              const next = $("nodes").querySelector(".branchStage");
              next?.scrollTo(...scroll);
              const focus = [...(next?.querySelectorAll(".loopConstantEdit") || [])]
                .find(b => b.dataset.bodyId === id);
              dialog.close();
              focus?.focus({preventScroll:true});
              return;
            }
          }
          dialog.close();
        } catch (error) {
          if (!dialog.open) return;
          alert.textContent = error.message;
          input.setAttribute("aria-invalid", "true");
          input.focus();
        }
      }, "primary");
      apply.id = "loopConstantApply";
      if (!bool && !text && !array) input.onkeydown = event => {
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

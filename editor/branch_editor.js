// Keep edits local until all keys and graph references can be committed together.
function editBranch(n, preview) {
  if (composing || drag || wire || document.querySelector("dialog[open]") ||
      !n || node(n.id) !== n || !isBranch(op(n))) return;
  const owner = project, before = str(project), library = defs().map(ref);
  const indices = new Map(library.map((d, i) => [str(d), i]));
  const text = n.op.text_branch;
  const initial = preview ? Object.keys(text.arms).indexOf(preview.key) : -1;
  if (preview && (initial < 0 || !preview.current())) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "branchEditor";
  dialog.setAttribute("aria-labelledby", "branchTitle");
  dialog.setAttribute("aria-describedby", "branchIntro");
  let busy = false;
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing || busy) e.preventDefault(); };
  el(dialog, "h2", text ? t("文字列分岐を編集", "Edit text branch")
    : t("真偽分岐を編集", "Edit Boolean branch")).id = "branchTitle";
  el(dialog, "p", n.id + " · " + (text
    ? t("空白や改行も区別します。一致するキーがない場合は既定の分岐先を実行します。",
      "Spaces and line breaks count. Unmatched keys use the default target.")
    : t("条件に応じて実行するサブグラフを選択してください。",
      "Choose the subgraph to run for each condition."))).id = "branchIntro";
  const rows = el(dialog, "div");
  rows.id = "branchRows";
  const fields = new WeakMap();
  const pageSize = 20;
  // Store only plain data off page, including unfinished edits to JSON keys.
  const drafts = text ? Object.keys(text.arms).map(key => {
    const escaped = key.includes("\r");
    return {value:escaped ? str(key) : key, escaped, target:text.arms[key]};
  }) : [];
  // Track the draft object across page changes, deletion and key reordering.
  const editing = drafts[initial];
  let previewKey;
  let fixed, page = 0, prev, next, status;
  const lastPage = () => Math.max(0, Math.ceil(drafts.length / pageSize) - 1);
  function updatePager() {
    if (!text) return;
    prev.disabled = busy || page === 0;
    next.disabled = busy || page === lastPage();
    status.textContent = (page + 1) + " / " + (lastPage() + 1);
    status.parentElement.hidden = !lastPage();
  }
  function remember() {
    if (!text) return;
    let index = page * pageSize;
    for (const row of rows.children) {
      if (row === fixed) break;
      const {input, select} = fields.get(row);
      const draft = drafts[index++];
      draft.value = input.value;
      draft.target = library[select.value] || draft.target;
    }
  }
  function renderPage(index) {
    page = Math.min(lastPage(), Math.max(0, index));
    while (rows.firstElementChild !== fixed) rows.firstElementChild.remove();
    for (const draft of drafts.slice(page * pageSize, (page + 1) * pageSize))
      addRow(t("キー", "Key"), draft.target, draft);
    rows.scrollTop = 0;
    updatePager();
  }
  function navigate(index) {
    if (busy || composing) return;
    remember();
    clearError();
    renderPage(index);
  }
  function addRow(label, target, draft) {
    const row = el(rows, "div", undefined, "branchRow");
    if (fixed) rows.insertBefore(row, fixed);
    const escaped = draft?.escaped;
    let input;
    if (!draft) {
      el(row, "label", label);
    } else {
      input = el(row, "textarea", undefined, "branchKey");
      input.value = draft.value;
      input.rows = input.value.includes("\n") ? 2 : 1;
      input.placeholder = t("空文字", "Empty string");
      input.setAttribute("aria-label", t("キー", "Key"));
      if (escaped) {
        input.title = t("改行を保持するため、引用符付きの JSON 文字列で編集します。",
          "Edit as a quoted JSON string to preserve line endings.");
        input.setAttribute("aria-label", t("キー (JSON)", "Key (JSON)"));
      }
    }
    const select = el(row, "select", undefined, "branchRef");
    select.setAttribute("aria-label", label + " · " + t("分岐先", "Branch target"));
    const display = r => r.id + " @" + r.version;
    const index = target ? indices.get(str(ref(target))) ?? -1 : -1;
    if (index < 0) select.add(new Option(target
      ? t("参照先なし", "Missing") + " · " + display(target)
      : t("選択してください", "Choose a target"), ""));
    if (index < 0) select.options[0].disabled = true;
    library.forEach((d, i) => select.add(new Option(display(d), String(i))));
    select.value = index < 0 ? "" : String(index);
    fields.set(row, {input, select});
    if (input) {
      button(row, t("削除", "Delete"), () => {
        if (busy || composing) return;
        remember();
        const index = drafts.indexOf(draft);
        drafts.splice(index, 1);
        clearError();
        renderPage(page);
        const focus = fields.get(rows.children[index - page * pageSize] || fixed);
        (focus.input || focus.select).focus();
      }, "branchDelete");
    }
    return row;
  }
  if (text) {
    fixed = addRow(t("既定", "Default"), text.default);
    fixed.classList.add("branchDefault");
    const pager = el(dialog, "div");
    pager.id = "branchPager";
    prev = button(pager, t("前へ", "Previous"), () => navigate(page - 1));
    prev.id = "branchPrev";
    status = el(pager, "span");
    status.id = "branchPage";
    status.setAttribute("aria-live", "polite");
    next = button(pager, t("次へ", "Next"), () => navigate(page + 1));
    next.id = "branchNext";
    renderPage(initial < 0 ? 0 : Math.floor(initial / pageSize));
    button(dialog, t("＋ キーを追加", "+ Add key"), () => {
      if (busy || composing) return;
      remember();
      const selected = fields.get(fixed).select.value;
      drafts.push({value:"", escaped:false, target:library[selected] || text.default});
      clearError();
      renderPage(lastPage());
      fields.get(fixed.previousElementSibling).input.focus();
    }).id = "branchAdd";
  } else {
    addRow(t("真", "True"), n.op.branch.when_true);
    addRow(t("偽", "False"), n.op.branch.when_false);
  }

  const error = el(dialog, "div");
  error.id = "branchError";
  error.setAttribute("role", "alert");
  function clearError() {
    error.textContent = "";
    rows.querySelector("[aria-invalid]")?.removeAttribute("aria-invalid");
  }
  rows.oninput = clearError;
  function invalid(control, message) {
    control.setAttribute("aria-invalid", "true");
    control.focus();
    throw Error(message);
  }
  function readTarget(row) {
    const {select} = fields.get(row);
    const target = library[select.value];
    if (!target) invalid(select, t("分岐先を選択してください。", "Choose a branch target."));
    return target;
  }
  function operation() {
    if (!text) return {branch:{
      when_true:readTarget(rows.firstElementChild), when_false:readTarget(rows.lastElementChild),
    }};
    remember();
    const entries = new Map();
    previewKey = null; // Removing the viewed key selects the default case.
    for (const [index, draft] of drafts.entries()) {
      function reject(field, message, row = index) {
        const at = Math.floor(row / pageSize);
        if (at !== page) renderPage(at);
        invalid(fields.get(rows.children[row % pageSize])[field], message);
      }
      const {escaped, target} = draft;
      let key = draft.value;
      if (escaped) {
        try {
          key = JSON.parse(key);
          if (typeof key !== "string") throw Error();
        } catch {
          reject("input", t("引用符付きの JSON 文字列を入力してください。", "Enter a quoted JSON string."));
        }
      }
      if (/[\uD800-\uDFFF]/u.test(key))
        reject("input", t("無効な Unicode 文字を修正してください。", "Correct the invalid Unicode text."));
      if (entries.has(key)) {
        // Re-focus the row being renamed, even if the unchanged duplicate
        // appears later in the table on a different page.
        const conflict = previewKey === key && key !== preview?.key ? drafts.indexOf(editing) : index;
        reject("input", t("キーが重複しています。", "Duplicate key.") + " " + str(key), conflict);
      }
      if (!target || !indices.has(str(ref(target))))
        reject("select", t("分岐先を選択してください。", "Choose a branch target."));
      if (draft === editing) previewKey = key;
      entries.set(key, target);
    }
    return {text_branch:{arms:Object.fromEntries(entries), default:readTarget(fixed)}};
  }
  function lock(value) {
    busy = value;
    dialog.setAttribute("aria-busy", String(busy));
    for (const control of dialog.querySelectorAll("button,select,textarea")) control.disabled = busy;
    updatePager();
  }
  const actions = el(dialog, "div", undefined, "branchActions");
  button(actions, t("取消", "Cancel"), () => {
    if (!composing && !busy) dialog.close();
  }).id = "branchCancel";
  button(actions, t("適用", "Apply"), async () => {
    if (composing || busy || !dialog.open) return;
    clearError();
    try {
      if (project !== owner || node(n.id) !== n || str(project) !== before ||
          (preview && !preview.current()))
        throw Error(t("編集対象が変わりました。開き直してください。",
          "The target changed. Reopen the editor."));
      const next = operation();
      lock(true);
      await applyBranchEdit(n, next, before, dialog, preview, previewKey);
      dialog.close();
      if (preview && loopExpanded(n))
        $("nodes").querySelector(".inlineBranch .branchChoice")?.focus({preventScroll:true});
    } catch (e) {
      error.textContent = e.message || String(e);
    } finally {
      if (busy) lock(false);
    }
  }, "primary").id = "branchApply";
  dialog.showModal();
  if (editing) {
    const input = fields.get(rows.children[initial % pageSize]).input;
    input.focus({preventScroll:true});
    input.select();
    input.scrollIntoView({block:"center", inline:"nearest"});
  }
}

// Validate the detached candidate without executing the graph or opening devices.
async function applyBranchEdit(n, operation, before, dialog, preview, previewKey) {
  if (str(n.op) === str(operation)) return;
  const owner = project, index = scope;
  const candidate = clone(project);
  const container = candidate.subgraphs[index - 1] || candidate;
  const changed = container.graph.nodes.find(child => child.id === n.id);
  changed.op = operation;
  await validateBranchCandidate(candidate, index, changed, before);
  if (!dialog.open || composing || owner !== project || index !== scope ||
      node(n.id) !== n || str(project) !== before || (preview && !preview.current()))
    throw Error(t("編集対象が変わりました。開き直してください。",
      "The target changed. Reopen the editor."));
  change(() => {
    n.op = operation;
    if (preview) {
      const source = node(n.inputs?.[0]);
      inlineBranchSelection.set(n, {
        spec:operation.text_branch, source, selector:source?.op.constant, key:previewKey,
      });
    }
  });
}

// Use the same check when wrapping operations. The matched body contains
// the original output and is not yet in the live definition index.
async function validateBranchCandidate(candidate, index, changed, before, matched) {
  const container = candidate.subgraphs[index - 1] || candidate;
  const {issue} = await encodeProject(candidate);
  if (issue) {
    // A valid project may not acquire a new error, including downstream.
    // For a draft, tolerate only the same pre-existing diagnostic and verify
    // the entire connected component in isolation.
    const baseline = await requestDocument(new TextEncoder().encode(before).buffer);
    if (baseline.issue !== issue) throw Error(issue);
    const focused = {schema_version:2, layout:{}, graph:{nodes:[]}, subgraphs:[]};
    if (index) {
      // A different draft error can mask failures in callers outside this
      // closure. Preserve the branch result type while those callers are unchecked.
      const result = matched ? typeOf(matched, matched.output) : typeOf(container, changed.id);
      if (str(typeOf(project.subgraphs[index - 1], changed.id)) !== str(result))
        throw Error(t("戻り型の変更前に既存のエラーを修正してください。",
          "Resolve existing errors before changing the result type."));
      focused.subgraphs = libraryClosure(candidate, container);
    } else {
      const byId = new Map(container.graph.nodes.map(child => [child.id, child]));
      const edges = new Map([...byId.keys()].map(id => [id, new Set()]));
      for (const child of byId.values()) {
        for (const id of [...(child.inputs || []), ...(child.after || [])]) {
          if (!byId.has(id)) continue;
          edges.get(child.id).add(id);
          edges.get(id).add(child.id);
        }
      }
      const connected = new Set([changed.id]);
      for (const id of connected)
        for (const neighbor of edges.get(id)) connected.add(neighbor);
      focused.graph.nodes = [...connected].map(id => byId.get(id));
      const targets = new Map();
      for (const child of focused.graph.nodes)
        for (const target of graphTargets(child.op)) targets.set(libraryKey(target), target);
      focused.subgraphs = libraryDependencies(candidate, targets.values());
    }
    const checked = await encodeProject(focused);
    if (checked.issue) throw Error(checked.issue);
  }
}

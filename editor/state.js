// One explicit worker request per run. The project and its undo stack stay untouched.
(() => {
  const dialog = $("stateDialog"), config = $("stateConfig"), steps = $("stateSteps");
  const graph = $("stateGraph"), initial = $("stateInitial"), instance = $("stateInstance");
  const run = $("stateRun"), add = $("stateAdd"), results = $("stateResults");
  let session = 0;
  const actions = {
    read: ["読出", "Read"], set: ["設定", "Set"],
    feedback: ["フィードバック", "Feedback"],
    apply: ["サブグラフ実行", "Apply"], reset: ["初期化", "Reset"],
  };
  function clear() {
    $("stateError").textContent = $("stateStatus").textContent = "";
    $("stateTable").hidden = true;
    results.replaceChildren();
  }
  function update() {
    clear();
    add.disabled = steps.childElementCount >= 256;
    run.disabled = !steps.childElementCount;
  }
  function append(op) {
    if (composing || steps.childElementCount >= 256) return;
    const row = el(steps, "div");
    const select = el(row, "select"), args = el(row, "input");
    select.setAttribute("aria-label", t("操作", "Operation"));
    for (const [code, label] of Object.entries(actions)) select.add(new Option(t(...label), code));
    select.value = op;
    args.spellcheck = false;
    args.setAttribute("aria-label", t("引数の配列（JSON）", "Arguments (JSON array)"));
    select.onchange = () => {
      args.disabled = ["reset", "read"].includes(select.value);
      args.value = ["set", "feedback"].includes(select.value) ? "[" + initial.value + "]" : "[]";
      update();
    };
    select.onchange();
    const remove = button(row, "−", () => {
      if (composing) return;
      row.remove();
      update();
    });
    remove.setAttribute("aria-label", t("操作を削除", "Delete step"));
    row.scrollIntoView({block: "nearest"});
  }
  function value(field, array) {
    try {
      const parsed = JSON.parse(field.value, (_, x) => {
        if (typeof x === "number" && !Number.isFinite(x)) throw Error();
        return x;
      });
      if (!array || Array.isArray(parsed)) return parsed;
    } catch { /* Explain the expected input below. */ }
    field.focus();
    throw Error(array ? t("引数は JSON 配列で入力してください。", "Enter arguments as a JSON array.")
      : t("初期値は JSON で入力してください。", "Enter the initial value as JSON."));
  }
  run.onclick = async () => {
    if (composing || config.inert) return;
    const ticket = ++session;
    clear();
    try {
      const plan = {
        graph: ref(defs()[graph.selectedIndex]),
        instance: instance.value,
        initial: value(initial, false),
        steps: Array.from(steps.children, row => ({
          op: row.querySelector("select").value,
          args: value(row.querySelector("input"), true),
        })),
      };
      config.inert = true;
      $("stateStatus").textContent = t("実行中…", "Running…");
      const input = new TextEncoder().encode(str({ project: str(project), plan })).buffer;
      const rows = await requestDocument(input, { state: true });
      if (session !== ticket || !dialog.open) return;
      for (const [i, { op, version, value, event, previous }] of rows.entries()) {
        const tr = el(results, "tr");
        el(tr, "td", i + 1);
        el(tr, "td", t(...actions[op]));
        el(tr, "td", version);
        const change = el(tr, "td", event ?? "—");
        if (event !== null) change.dataset.event = event;
        const display = value => isSetValue(value) || isBitSetValue(value) || isPathValue(value) || Array.isArray(value?.bytes) ? brief(value) : str(value);
        el(tr, "td", display(value));
        el(tr, "td", op === "feedback" ? display(previous) : "—");
      }
      $("stateStatus").textContent = rows.length + t(" 操作完了", " steps completed");
      $("stateTable").hidden = false;
    } catch (error) {
      if (session !== ticket || !dialog.open) return;
      clear();
      $("stateError").textContent = error.message;
    } finally {
      if (ticket === session) config.inert = false;
    }
  };
  config.oninput = clear;
  add.onclick = () => append("apply");
  $("stateClose").onclick = () => dialog.close();
  dialog.onkeydown = event => event.stopPropagation();
  $("stateOpen").onclick = () => {
    if (composing) return;
    if (job || dbg.worker) return fail(t("実行またはデバッグを終了してください。", "Finish running or debugging first."));
    if (!commitPanel()) return;
    session++;
    config.inert = false;
    clear();
    for (const [id, ja, english] of [
      ["Title", "状態保持サブグラフ", "Stateful subgraph"],
      ["Intro", "実行ごとに初期値から開始します。サブグラフの第1入力に現在値を渡し、出力を次の状態にします。",
        "Each run starts fresh. The first input receives the current value and the main output becomes the next state."],
      ["GraphLabel", "サブグラフ", "Subgraph"],
      ["InstanceLabel", "インスタンス ID", "Instance ID"],
      ["InitialLabel", "初期値（JSON）", "Initial value (JSON)"],
      ["Hint", "引数は JSON 配列で入力します。設定・フィードバックには [10]、サブグラフ実行には追加の入力だけを指定します。最大256操作。",
        "Enter arguments as a JSON array. Use [10] for Set or Feedback. For Apply, supply only the extra inputs. Up to 256 steps."],
      ["Add", "＋ 操作を追加", "+ Add step"], ["Run", "実行", "Run steps"],
      ["Op", "操作", "Operation"], ["Version", "状態の版", "Version"],
      ["Change", "変更イベント ID", "Change event ID"], ["Value", "更新後の値", "Current value"], ["Previous", "フィードバック出力（直前の値）", "Feedback output (previous value)"],
    ]) $("state" + id).textContent = t(ja, english);
    $("stateClose").setAttribute("aria-label", t("閉じる", "Close"));
    config.hidden = !defs().length;
    if (config.hidden) {
      $("stateStatus").textContent = t("サブグラフがありません。例「accumulator」で試せます。",
        "No subgraphs available. Try the accumulator example.");
    } else {
      options(graph, defs().map(d => d.id + " @" + d.version), Math.max(0, scope - 1));
      instance.value = t("測定A", "A");
      initial.value = "0";
      steps.replaceChildren();
      for (const op of ["read", "apply", "reset"]) append(op);
    }
    dialog.showModal();
  };
})();

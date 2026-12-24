// An isolated host call. Selections, arguments and output stay in this dialog.
function openRecursive() {
  if (composing || document.querySelector("dialog[open]") || $("recursiveDialog")) return;
  const owner = project, source = str(project), language = en;
  const keys = defs().map(ref);
  const dialog = el(document.body, "dialog");
  dialog.id = "recursiveDialog";
  dialog.setAttribute("aria-labelledby", "recTitle");
  const header = el(dialog, "div", undefined, "recHeader");
  el(header, "h2", t("再帰呼び出し", "Recursive call")).id = "recTitle";
  button(header, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
  el(dialog, "p", t("4つの役割にサブグラフを割り当てます。メインは実行せず、設定と結果は保存しません。",
    "Choose a subgraph for each role. The main graph stays idle. Settings and results are temporary."));
  const roles = el(dialog, "div", undefined, "recRoles");
  function role(id, title, guide) {
    const label = el(roles, "label", title);
    const select = el(label, "select");
    select.id = id;
    select.add(new Option(t("選択してください", "Choose a definition"), ""));
    for (const key of keys) select.add(new Option(key.id + " @" + key.version, str(key)));
    el(label, "small", guide);
    return select;
  }
  const guard = role("recGuard", t("終了条件", "Guard"),
    t("引数から真偽値を返します。真なら終了します。", "Return true to stop descending."));
  const base = role("recBase", t("基底処理", "Base"),
    t("終了条件が真のとき、引数から結果を返します。", "Return the result for the current arguments when the guard is true."));
  const descend = role("recDescend", t("次の引数", "Descend"),
    t("主出力と追加出力を順に次の呼び出しへ渡します。", "Pass the primary output and exports in order to the next call."));
  const combine = role("recCombine", t("結果の合成", "Combine"),
    t("元の引数と子の結果から、この階層の結果を返します。", "Combine the current arguments with the child result."));
  const args = el(el(dialog, "label", t("全引数（JSON 配列）", "All arguments (JSON array)")), "textarea");
  args.id = "recArgs";
  args.rows = 3;
  args.spellcheck = false;
  args.value = "[]";
  const limit = el(el(dialog, "label", t("深さ上限（初回は1）", "Depth limit (first call is 1)")), "input");
  limit.id = "recLimit";
  limit.type = "number";
  limit.min = "1";
  limit.max = "4294967295";
  limit.step = "1";
  limit.value = "4";
  const controls = [guard, base, descend, combine];
  const ids = ["atZero", "unit", "decrement", "product"];
  const bar = el(dialog, "div", undefined, "recActions");
  const sample = button(bar, t("階乗の設定を入力", "Fill factorial example"), () => {
    if (composing || sample.disabled || !dialog.open) return;
    reset();
    controls.forEach((control, i) => { control.value = str({id:ids[i], version:1}); });
    args.value = "[3]";
    limit.value = "4";
  });
  sample.id = "recSample";
  sample.disabled = !ids.every(id => keys.filter(k => k.id === id && k.version === 1).length === 1);
  const run = button(bar, t("再帰を実行", "Run recursion"), executeCall, "primary");
  run.id = "recRun";
  const status = el(bar, "span");
  status.setAttribute("role", "status");
  const error = el(dialog, "div");
  error.id = "recError";
  error.setAttribute("role", "alert");
  el(dialog, "h3", t("結果（JSON）", "Result (JSON)"));
  const result = el(dialog, "pre");
  result.id = "recResult";
  result.tabIndex = 0;
  let request;
  function reset() {
    request?.abort();
    request = null;
    run.disabled = false;
    status.textContent = error.textContent = result.textContent = "";
  }
  function unchanged() {
    if (job || dbg.worker) throw Error(t("実行終了後に操作してください。", "Wait for execution to finish."));
    if (project !== owner || source !== str(project) || language !== en)
      throw Error(t("画面が変わりました。開き直してください。", "The editor changed. Reopen this dialog."));
  }
  function snapshot() {
    return [...controls.map(select => select.value), args.value, limit.value];
  }
  async function executeCall() {
    if (composing || request || !dialog.open) return;
    reset();
    const before = snapshot();
    const current = request = new AbortController();
    const stale = () => request !== current || !dialog.open || composing ||
      snapshot().some((value, i) => value !== before[i]);
    run.disabled = true;
    try {
      unchanged();
      if (controls.some(select => select.selectedIndex < 1))
        throw Error(t("4つの役割をすべて選択してください。", "Select all four roles."));
      if (!/^[0-9]+$/.test(limit.value) || !limit.validity.valid)
        throw Error(t("深さ上限は1～4294967295の整数です。", "Enter a depth limit from 1 to 4294967295."));
      if (args.value.includes("\0"))
        throw Error(t("引数に NUL 文字は使えません。", "Arguments cannot contain a raw NUL character."));
      const [guard, base, descend, combine] = controls.map(select => keys[select.selectedIndex - 1]);
      const header = str({guard, base, descend, combine, limit:limit.valueAsNumber});
      // Preserve exact numeric text and duplicate members for the Rust parser.
      const input = new TextEncoder().encode(header + "\0" + args.value + "\0" + source);
      status.textContent = t("実行中…", "Running…");
      const {output} = await requestDocument(input.buffer, {recursive:true}, current.signal);
      if (stale()) return;
      unchanged();
      if (typeof output !== "string") throw Error(t("結果を取得できません。", "No result received."));
      result.textContent = output;
    } catch (e) {
      if (!stale()) error.textContent = e.message;
    } finally {
      if (request === current) {
        request = null;
        run.disabled = false;
        status.textContent = "";
      }
    }
  }
  dialog.oninput = dialog.onchange = reset;
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { reset(); dialog.remove(); };
  dialog.showModal();
}

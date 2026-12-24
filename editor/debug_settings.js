// Profiles are explicit labels on a separate file, never part of the graph.
function openDebugSettings() {
  if (composing || dbg.worker || $("debugSettings") || document.querySelector("dialog[open]")) return;
  const owner = project;
  const dialog = el(document.body, "dialog");
  dialog.id = "debugSettings";
  dialog.setAttribute("aria-labelledby", "debugSettingsTitle");
  el(dialog, "h2", t("デバッグ設定", "Debug settings")).id = "debugSettingsTitle";
  el(dialog, "p", t("IDは設定の照合に使います。本人認証は行いません。停止条件に機密情報が含まれる場合はファイルの共有にご注意ください。",
    "IDs match settings to a profile. They do not authenticate users. Review breakpoint conditions for sensitive information before sharing."));
  function fieldId(id, caption, value) {
    const input = el(el(dialog, "label", caption), "input");
    input.id = id;
    input.type = "text";
    input.autocomplete = "off";
    input.spellcheck = false;
    input.value = value ?? "";
    input.oninput = changed;
    input.addEventListener("compositionstart", changed);
    input.addEventListener("compositionend", () => queueMicrotask(changed));
    return input;
  }
  const user = fieldId("debugUser", t("利用者 ID", "User ID"), dbg.identity?.user);
  const doc = fieldId("debugDocument", t("文書 ID", "Document ID"), dbg.identity?.document);
  const bind = button(dialog, t("この ID を使用", "Use these IDs"), switchProfile);
  bind.id = "debugSwitch";
  const tools = el(dialog, "div", undefined, "debugSettingsTools");
  const save = button(tools, t("設定を書き出す", "Export settings"), () => processFile(null));
  save.id = "debugExport";
  const file = el(el(tools, "label", t("設定を読み込む（JSON）", "Import settings (JSON)")), "input");
  file.type = "file";
  file.id = "debugImport";
  file.accept = ".json,application/json";
  file.onchange = () => {
    const selected = file.files[0];
    file.value = "";
    if (selected) processFile(selected);
  };
  const status = el(dialog, "p");
  status.id = "debugSettingsStatus";
  status.setAttribute("role", "status");
  button(dialog, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).id = "debugSettingsClose";

  let revision = 0;
  function ready() {
    return dialog.open && dialog.isConnected && !composing && !dbg.worker && project === owner;
  }
  function bound() {
    return dbg.identity?.user === user.value && dbg.identity?.document === doc.value;
  }
  function changed() {
    revision++;
    bind.disabled = !ready() || !validDebugId(user.value) || !validDebugId(doc.value);
    save.disabled = file.disabled = bind.disabled || !bound();
    status.textContent = bound() ? t("この ID の設定を使用中です。", "Using these IDs.") :
      dbg.identity ? t("ID を変更すると現在のデバッグ設定は消去されます。",
        "Switching IDs clears the current debug settings.") :
        t("最初に指定した ID に現在の停止点とプローブを引き継ぎます。",
          "The first profile keeps the current breakpoints and probes.");
  }
  function switchProfile() {
    if (!ready() || bind.disabled || bound() || !validDebugId(user.value) || !validDebugId(doc.value)) return;
    if (dbg.identity) {
      if (!confirm(t("現在の停止点、プローブ、デバッグ履歴を消去して ID を変更しますか？",
        "Clear the current breakpoints, probes and debug history and switch IDs?"))) return;
      const open = dbg.open;
      if (dbg.state === "done" && result && mirrorSessions.get(result) === dbg.transferRun) {
        result = null;
        trace = false;
      }
      resetDebug(true);
      dbg.open = open;
      draw();
      report();
    }
    dbg.identity = {user:user.value, document:doc.value};
    changed();
  }
  async function processFile(selected) {
    if (!ready() || !bound() || save.disabled) return;
    const identity = dbg.identity, ticket = ++revision;
    const valid = () => ticket === revision && ready() && identity === dbg.identity && bound();
    save.disabled = file.disabled = true;
    status.textContent = t("設定を確認中…", "Checking settings…");
    try {
      if (selected && selected.size > 1048576) throw Error("> 1 MiB");
      const bytes = selected ? new Uint8Array(await selected.arrayBuffer()) :
        new TextEncoder().encode(str(currentDebugSettings()));
      if (!valid()) return;
      const config = await checkDebugSettings(bytes, identity);
      if (!valid()) return;
      if (selected) {
        const missing = applyDebugSettings(config);
        status.textContent = t("読み込み完了。参照先がなく無効にした設定は " + missing + " 件です。",
          "Imported. Disabled " + missing + " settings with missing targets.");
      } else {
        downloadBytes(new TextEncoder().encode(str(config)), "debug.json");
        status.textContent = t("設定を書き出しました。", "Settings exported.");
      }
    } catch (error) {
      if (valid()) status.textContent = t("設定エラー · ", "Settings error · ") + error.message;
    } finally {
      if (ticket === revision) save.disabled = file.disabled = !valid();
    }
  }
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { revision++; dialog.remove(); };
  dialog.showModal();
  changed();
  user.focus();
}

function currentDebugSettings() {
  return {
    version:1, ...dbg.identity,
    breaks:[...dbg.breaks.values()].map(({graph,id,condition}) =>
      ({graph:graph ?? null, id, ...(condition ? {condition:condition.text} : {})})),
    probes:[...dbg.probes.values()].map(({graph,id}) => ({graph:graph ?? null,id})),
  };
}
function validDebugId(id) {
  return id.trim().length > 0 && !id.includes("\0") && id.length <= 1048576 &&
    new TextDecoder("utf-8",{ignoreBOM:true}).decode(new TextEncoder().encode(id)) === id;
}
function checkDebugSettings(bytes, identity) {
  // The two identifiers travel as UTF-8 WASI arguments terminated by NUL.
  if (bytes.byteLength > 1048576) throw Error("> 1 MiB");
  for (const id of [identity.user, identity.document]) {
    if (!validDebugId(id))
      throw Error(t("ID を確認してください。", "Check the IDs."));
  }
  return requestDocument(bytes, {debugConfig:identity});
}
function applyDebugSettings(config) {
  // Stage everything before touching the current profile. Do not run a graph.
  const targets = new Set();
  for (const graph of [null, ...defs()]) {
    for (const node of (graph || project).graph.nodes)
      targets.add(debugKey(graph, node.id));
  }
  const breaks = new Map(), probes = new Map();
  let missing = 0;
  for (const [entries, map] of [[config.breaks, breaks], [config.probes, probes]]) {
    for (const {graph, id, condition} of entries) {
      const entry = {graph,id};
      if (condition !== undefined) {
        try { entry.condition = parseDebugCondition(condition.trim()); }
        catch { throw Error(t("停止条件が正しくありません。", "Invalid breakpoint condition.")); }
      }
      const key = debugKey(graph, id);
      if (targets.has(key)) map.set(key,entry);
      else missing++;
    }
  }
  dbg.breaks = breaks;
  dbg.probes = probes;
  dbg.open = true;
  $("watch").dataset.tab = breaks.size ? "breakpoints" : "probes";
  renderDebug();
  return missing;
}

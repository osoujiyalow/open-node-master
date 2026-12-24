// Keep user-provided descriptions as plain text, including any markup.
async function openPortHelp(target) {
  if (composing || document.querySelector("dialog[open]") || $("portHelpDialog")) return;
  const owner = project, source = str(owner), language = en;
  const request = new AbortController(), {signal} = request;
  const dialog = el(document.body, "dialog");
  dialog.id = "portHelpDialog";
  dialog.setAttribute("aria-labelledby", "portHelpTitle");
  const header = el(dialog, "div", undefined, "portHelpHeader");
  el(header, "h2", t("端子ヘルプ", "Port help")).id = "portHelpTitle";
  button(header, t("閉じる", "Close"), () => {
    if (!composing) dialog.close();
  }).type = "button";
  const error = el(dialog, "div");
  error.id = "portHelpError";
  error.setAttribute("role", "alert");
  const text = el(dialog, "pre", t("読み込み中…", "Loading…"));
  text.id = "portHelpText";
  text.tabIndex = 0;
  text.setAttribute("aria-busy", "true");
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => {
    request.abort();
    dialog.remove();
  };
  dialog.showModal();

  const stale = () => {
    if (signal.aborted || !dialog.open || !dialog.isConnected) return true;
    if (project === owner && en === language && str(project) === source) return false;
    dialog.close();
    return true;
  };
  try {
    const def = lookup(target);
    if (!def) throw Error(t("参照先がありません。", "Missing definition."));
    const input = new TextEncoder().encode(source);
    const {help} = await requestDocument(input.buffer, {portHelp:defs().indexOf(def)}, signal);
    if (stale()) return;
    if (typeof help !== "string")
      throw Error(t("ヘルプを取得できません。", "Could not read port help."));
    text.textContent = help;
  } catch (e) {
    if (stale()) return;
    text.textContent = "";
    error.textContent = e.message;
  } finally {
    text.removeAttribute("aria-busy");
  }
}

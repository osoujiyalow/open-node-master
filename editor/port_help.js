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

// Match the SDK's type_name for serializable parameter types. A draft
// may have an incomplete declaration. Never infer it from the wire.
function declaredPinType(ty) {
  if (ty === "number") return "f64";
  if (ty === "bool" || ty === "text") return ty;
  if (ty === "array") return "array<f64>";
  if (!ty || typeof ty !== "object" || Object.keys(ty).length !== 1) return null;
  if (numericKinds.includes(ty.scalar) && ty.scalar !== "f64") return ty.scalar;
  if (numericKinds.includes(ty.vector)) return "vector<" + ty.vector + ">";
  const tensor = ty.tensor;
  if (numericKinds.includes(tensor?.dtype) && Number.isSafeInteger(tensor.rank) &&
      tensor.rank > 0 && Object.keys(tensor).length === 2)
    return "tensor<" + tensor.dtype + ", " + tensor.rank + ">";
  return null;
}

// SUB-003/011. Parameter order follows the declared index, not the order
// of nodes in the definition. Do not present an ambiguous draft as a contract.
function callPinInfo(call) {
  const body = uniqueBranchTarget(call);
  if (!body) return;
  const args = params(body);
  const ids = new Map();
  for (const n of body.graph.nodes) ids.set(n.id, ids.has(n.id) ? null : n);
  if (args.some((n, i) => n.op.param.index !== i || ids.get(n.id) !== n)) return;
  return (pin, index, out, source) => {
    const port = out ? ids.get(body.output) : args[index];
    if (!port?.id?.trim()) return;
    const names = port.label?.split(" / ");
    const name = names?.length === 2 ? t(...names) : port.label;
    pin.dataset.port = port.id;
    const details = [port.id, name && name !== port.id && name !== source ? name : null];
    if (!out) {
      const value = port.op.param.default;
      const required = value === undefined || value === null;
      pin.dataset.required = String(required);
      const type = declaredPinType(port.op.param.ty);
      details.push(type ? t("期待型 ", "Expected ") + type : t("宣言型不明", "Unknown declared type"));
      details.push(required ? t("必須", "Required") : t("任意 · 既定値 ", "Optional · Default ") + brief(value));
      if (required && !pin.classList.contains("connected")) {
        pin.classList.add("requiredMissing");
        pin.setAttribute("aria-invalid", "true");
      }
    }
    pin.title += " · " + details.filter(Boolean).join(" · ");
    pin.setAttribute("aria-label", pin.title);
  };
}

function callHelpAction(action, n) {
  if (op(n) !== "call" || !n.id?.trim() || nodes().filter(item => item.id === n.id).length !== 1) return;
  const target = uniqueBranchTarget(n.op.call);
  if (!target) return;
  const key = ref(target);
  action("port-help", t("端子ヘルプ", "Port help") + " · " + key.id + " @" + key.version, () => {
    if (node(n.id) !== n || !same(key, n.op.call) || uniqueBranchTarget(key) !== target) return;
    openPortHelp(key);
  });
}

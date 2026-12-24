// UI-018. Preserve the exact unit string on this output object only.
// A presentation preference never changes the measured value or project.
const outputUnits = new WeakMap();
function unitSelector(card, node, redraw) {
  const label = el(card, "label", t("単位", "Unit"), "unitLabel");
  const field = el(label, "input", undefined, "displayUnit");
  field.type = "text";
  field.spellcheck = false;
  field.autocomplete = "off";
  field.value = outputUnits.get(node) ?? "";
  el(label, "small", t("数値換算なし", "No numeric conversion"), "unitNote");

  let editing = false;
  function commit() {
    if (editing || !field.isConnected || !card.contains(field)) return;
    if (field.value === (outputUnits.get(node) ?? "")) return;
    if (field.value) outputUnits.set(node, field.value);
    else outputUnits.delete(node);
    redraw();
  }
  field.addEventListener("compositionstart", () => { editing = true; });
  field.addEventListener("compositionend", () => {
    editing = false;
    // Read the restored field after a cancelled selection replacement.
    queueMicrotask(commit);
  });
  field.oninput = event => {
    if (!event.isComposing) commit();
  };
  return displayText => {
    const unit = outputUnits.get(node);
    return unit ? displayText + " " + unit : displayText;
  };
}

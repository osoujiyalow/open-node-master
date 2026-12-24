// The dial edits one draft. It never starts the graph or writes files.
const dialSettings = new WeakMap();
function addDial(row, node, field, name) {
  const open = button(row, t("ダイヤル", "Dial"), () => {
    if (job || composing || !field.isConnected || $("dialDialog")) return;
    const owner = project, before = field.value;
    const initial = Number.isFinite(field.valueAsNumber) ? field.valueAsNumber : node.op.constant;
    const settings = dialSettings.get(node) || [Math.min(initial, 0), Math.max(initial, 100), 0.1];
    const dialog = el(document.body, "dialog");
    dialog.id = "dialDialog";
    dialog.setAttribute("aria-labelledby", "dialTitle");
    dialog.onclose = () => dialog.remove();
    dialog.oncancel = e => { if (composing) e.preventDefault(); };
    el(dialog, "h2", name).id = "dialTitle";
    const face = el(dialog, "div", undefined, "dialFace");
    const knob = el(face, "button");
    knob.type = "button";
    knob.id = "dialKnob";
    knob.setAttribute("role", "slider");
    knob.setAttribute("aria-label", name);
    knob.setAttribute("aria-describedby", "dialHelp");
    const output = el(dialog, "output");
    output.id = "dialOutput";
    el(dialog, "p", t("外周を時計回りにドラッグすると増加します。矢印キーは1度ずつ調整します。",
      "Drag clockwise along the rim to increase. Arrow keys adjust by one degree.")).id = "dialHelp";
    const group = el(dialog, "div", undefined, "sliderSettings");
    function config(id, caption, value) {
      const label = el(group, "label", caption);
      const input = el(label, "input");
      input.type = "number";
      input.step = "any";
      input.value = value;
      input.id = id;
      return input;
    }
    const min = config("dialMin", t("下限", "Min"), settings[0]);
    const max = config("dialMax", t("上限", "Max"), settings[1]);
    const sensitivity = config("dialSensitivity", t("感度 / 度", "Units / degree"), settings[2]);
    const error = el(dialog, "div");
    error.id = "dialError";
    error.setAttribute("role", "alert");
    const actions = el(dialog, "div", undefined, "sliderActions");
    button(actions, t("取消", "Cancel"), () => { if (!composing) dialog.close(); }).id = "dialCancel";
    const apply = button(actions, t("入力欄に反映", "Set input"), () => {
      if (composing || job || !dialog.open || !state) return;
      if (!field.isConnected || project !== owner || before !== field.value) {
        error.textContent = t("入力が変わりました。開き直してください。", "Input changed. Reopen the dial.");
        return;
      }
      dialSettings.set(node,[state.min,state.max,state.sensitivity]);
      field.value = str(state.value);
      field.dispatchEvent(new Event("input", {bubbles:true}));
      dialog.close();
      field.focus();
    }, "primary");
    apply.id = "dialApply";
    let state, requested = initial;
    function write(value) {
      if (!state || !dialog.open || !Number.isFinite(value)) return;
      state.value = value;
      const angle = 270 * sliderPosition(value, state.min, state.max);
      face.style.setProperty("--sweep", angle + "deg");
      knob.setAttribute("aria-valuenow", String(value));
      output.value = str(value);
    }
    function configure() {
      const next = {min:min.valueAsNumber, max:max.valueAsNumber, sensitivity:sensitivity.valueAsNumber};
      try {
        const value = dialValue(0,0,requested,next.sensitivity,next.min,next.max);
        state = next;
        knob.setAttribute("aria-valuemin", String(next.min));
        knob.setAttribute("aria-valuemax", String(next.max));
        knob.disabled = apply.disabled = false;
        error.textContent = "";
        write(value);
      } catch (e) {
        state = undefined;
        knob.disabled = apply.disabled = true;
        knob.removeAttribute("aria-valuenow");
        error.textContent = e.message;
        output.value = "";
      }
    }
    for (const input of [min,max,sensitivity]) input.oninput = configure;
    bindDial(knob, () => state, value => { requested = value; write(value); });
    dialog.showModal();
    configure();
    knob.focus();
  }, "dialOpen");
  open.disabled = !!job;
  open.setAttribute("aria-haspopup", "dialog");
}
// UI-008. Use the same decimal units as the slider. Subtract and multiply
// before converting to a Number, even if an intermediate exceeds f64.
function dialValue(previousAngle, angle, current, sensitivity, min, max) {
  if (!Number.isFinite(sensitivity) || sensitivity <= 0)
    throw Error(t("感度は正の有限値にしてください。", "Use a positive finite sensitivity."));
  const {units:[low, high, previous, next, value, rate, one], power} =
    sliderUnits(min, max, previousAngle, angle, current, sensitivity, 1);
  const turn = 360n * one;
  let delta = (next - previous) % turn;
  // At exactly half a turn, preserve the sign of the original gesture.
  if (delta > turn / 2n) delta -= turn;
  if (delta < -turn / 2n) delta += turn;
  const result = value * one + delta * rate;
  if (result <= low * one) return min;
  if (result >= high * one) return max;
  if (delta === 0n) return current;
  return Number(result + "e" + (2 * power));
}

function bindDial(element, read, write) {
  element.style.touchAction = "none";
  let pointer, previous;
  function finish(event) {
    if (pointer === undefined || (event.pointerId !== undefined && event.pointerId !== pointer)) return;
    const id = pointer;
    pointer = previous = undefined;
    window.removeEventListener("blur", finish);
    if (element.hasPointerCapture(id)) element.releasePointerCapture(id);
  }
  function point(event) {
    const bounds = element.getBoundingClientRect();
    const x = event.clientX - bounds.left - bounds.width / 2;
    const y = event.clientY - bounds.top - bounds.height / 2;
    const dead = Math.max(3, Math.min(bounds.width, bounds.height) * 0.08);
    if (Math.hypot(x, y) <= dead) return;
    return {x, y, dead, angle:Math.atan2(x, -y) * 180 / Math.PI};
  }
  function move(event) {
    if (event.pointerId !== pointer) return;
    if (element.disabled || !element.isConnected) return finish(event);
    const from = previous;
    previous = point(event);
    if (!from || !previous) return;
    const dx = previous.x - from.x, dy = previous.y - from.y;
    const length2 = dx * dx + dy * dy;
    if (!length2) return;
    // Even when a fast drag produces no event inside the center, never
    // turn a straight line through it into an accidental half revolution.
    const ratio = -(from.x * dx + from.y * dy) / length2;
    if (ratio > 0 && ratio < 1 &&
        Math.hypot(from.x + ratio * dx, from.y + ratio * dy) <= previous.dead) return;
    const {value, sensitivity, min, max} = read();
    write(dialValue(from.angle, previous.angle, value, sensitivity, min, max));
  }
  element.addEventListener("pointerdown", event => {
    if (element.disabled || pointer !== undefined || !event.isPrimary || event.button !== 0) return;
    try { element.setPointerCapture(event.pointerId); } catch { return; }
    pointer = event.pointerId;
    previous = point(event);
    window.addEventListener("blur", finish);
    element.focus({preventScroll:true});
    event.preventDefault();
  });
  element.addEventListener("pointermove", move);
  element.addEventListener("pointerup", event => {
    try { move(event); } finally { finish(event); }
  });
  for (const type of ["pointercancel", "lostpointercapture", "blur"])
    element.addEventListener(type, finish);
  element.addEventListener("keydown", event => {
    if (element.disabled || event.defaultPrevented || event.isComposing || event.keyCode === 229 ||
        event.altKey || event.metaKey || event.ctrlKey) return;
    const key = event.key;
    const step = key === "ArrowUp" || key === "ArrowRight" ? 1 :
      key === "ArrowDown" || key === "ArrowLeft" ? -1 : 0;
    if (!step && key !== "Home" && key !== "End") return;
    event.preventDefault();
    const {value, sensitivity, min, max} = read();
    write(key === "Home" ? min : key === "End" ? max :
      dialValue(0, step, value, sensitivity, min, max));
  });
}

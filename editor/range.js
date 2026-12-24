// UI-019. Compare within the declared type. Keep each literal intact for
// storage and for the correction notice, including signed zero and u64 text.
function checkRange(value, min, max, policy = "reject") {
  if (policy !== "reject" && policy !== "clamp")
    throw Error(t("範囲外の処理を選択してください。", "Choose how to handle out-of-range values."));

  const values = [value, min, max];
  const dtype = value?.dtype;
  let numbers;
  if (values.every(Number.isFinite)) {
    numbers = values;
  } else {
    if (!numericKinds.includes(dtype) || !values.every(v =>
      v?.dtype === dtype && typeof v.value === "string" && !Array.isArray(v) &&
      Object.hasOwn(v, "dtype") && Object.hasOwn(v, "value") && Object.keys(v).length === 2))
      throw Error(t("値・下限・上限には同じ型の有限の数値を指定してください。",
        "Use finite numbers of the same type for the value and both bounds."));
    numbers = values.map(v => {
      const text = numericLiteral(dtype, v.value).value;
      if (dtype === "f32") return decimalF32(text);
      if (dtype === "f64") return Number(text);
      return BigInt(text);
    });
  }

  const [number, low, high] = numbers;
  if (low > high)
    throw Error(t("下限が上限を超えています。", "The minimum exceeds the maximum."));
  if (number >= low && number <= high) return {value, correction:null};
  if (policy === "reject")
    throw Error(t("値が指定範囲外です。", "The value is outside the specified range."));
  const corrected = number < low ? min : max;
  return {value:corrected, correction:{original:value, corrected}};
}

// UI-019. Bounds are local to a particular control, not a project-wide rule.
const inputBounds = new WeakMap();
const rangeNotices = new WeakMap();
function setupRange(row, node, original) {
  const prefs = inputBounds.get(node) ?? {min:"", max:"", policy:"reject", open:false};
  const details = el(row, "details", undefined, "rangeSettings");
  details.open = prefs.open;
  const summary = el(details, "summary");
  function field(caption, cls, value) {
    const input = el(el(details, "label", caption), "input", undefined, cls);
    input.type = "text";
    input.value = value;
    input.disabled = !!job;
    return input;
  }
  const min = field(t("下限", "Minimum"), "rangeMin", prefs.min);
  const max = field(t("上限", "Maximum"), "rangeMax", prefs.max);
  const policy = el(el(details, "label", t("範囲外", "Outside")), "select", undefined, "rangePolicy");
  policy.add(new Option(t("拒否", "Reject"), "reject"));
  policy.add(new Option(t("端点に補正", "Clamp"), "clamp"));
  policy.value = prefs.policy;
  policy.disabled = !!job;
  el(details, "small", t("両欄を空にすると制限を解除します。", "Clear both bounds to disable."));
  function remember() {
    if (!details.isConnected) return;
    Object.assign(prefs, {min:min.value, max:max.value, policy:policy.value, open:details.open});
    inputBounds.set(node, prefs);
    caption();
  }
  function caption() {
    summary.textContent = t("入力範囲", "Input range") +
      (prefs.min || prefs.max ? " · " + prefs.min + " … " + prefs.max + " · " + policy.selectedOptions[0].textContent : "");
  }
  caption();
  details.ontoggle = remember;
  details.oninput = e => { if (!e.isComposing) remember(); };
  details.onchange = remember;
  details.addEventListener("compositionend", () => queueMicrotask(remember));
  return value => {
    remember();
    if (!min.value && !max.value) return {value, correction:null};
    const parse = text => original?.dtype ? numericLiteral(original.dtype, text)
      : Number(numericLiteral("f64",text).value);
    return checkRange(value, parse(min.value), parse(max.value), policy.value);
  };
}

function showCorrections(root) {
  const output = el(root, "div");
  output.id = "dashCorrection";
  output.setAttribute("role", "status");
  const corrections = rangeNotices.get(project);
  if (!corrections?.length) return;
  const display = v => v?.value ?? str(v);
  output.textContent = t("補正結果", "Corrections") + " · " +
    corrections.map(([id, {original, corrected}]) =>
      id + "  " + display(original) + " → " + display(corrected)).join(" / ");
}

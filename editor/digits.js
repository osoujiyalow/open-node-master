// UI-017. Match statistics::display on the stored binary64 value, including
// negative zero. Decimal conversion before rounding can change a tie.
function displayDigits(value, digits) {
  if (!Number.isInteger(digits) || digits < 0 || digits > 15)
    throw Error(t("小数桁数は0～15の整数で指定してください。",
      "Use an integer from 0 to 15 for decimal places."));
  if (!Number.isFinite(value))
    throw Error(t("有限の数値を指定してください。", "Use a finite number."));

  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  const bits = view.getBigUint64(0);
  const sign = bits >> 63n ? "-" : "";
  const exponent = (bits >> 52n) & 0x7ffn;
  const implicit = 1n << 52n;
  const fraction = bits & (implicit - 1n);
  // Subnormals have no implicit leading bit and use the lowest normal scale.
  const mantissa = exponent ? implicit + fraction : fraction;
  const power = (exponent || 1n) - 1023n - 52n;
  const scaled = mantissa * 10n ** BigInt(digits);
  let rounded;
  if (power >= 0n) {
    rounded = scaled << power;
  } else {
    const divisor = 1n << -power;
    rounded = scaled / divisor;
    const twice = 2n * (scaled % divisor);
    if (twice > divisor || (twice === divisor && rounded % 2n === 1n)) rounded++;
  }
  const text = String(rounded).padStart(digits + 1, "0");
  return sign + (digits ? text.slice(0, -digits) + "." + text.slice(-digits) : text);
}

// Display preferences follow a single output node, never another file's ID.
const outputDigits = new WeakMap();
function digitSelector(card, node, redraw) {
  const caption = el(card, "label", t("小数桁数", "Decimal places"), "digitLabel");
  const select = el(caption, "select", undefined, "displayDigits");
  select.add(new Option(t("自動", "Auto"), "auto"));
  for (let i = 0; i <= 15; i++) select.add(new Option(String(i), String(i)));
  select.value = outputDigits.get(node) ?? "auto";
  select.onchange = () => {
    const choice = select.value;
    if (!/^(?:auto|[0-9]|1[0-5])$/.test(choice)) {
      select.value = outputDigits.get(node) ?? "auto";
      return;
    }
    outputDigits.set(node, choice);
    redraw();
  };
  return value => select.value === "auto" ? str(value) : displayDigits(value, Number(select.value));
}

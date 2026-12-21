// Keep typed literals as decimal text until the Rust engine reads them.
const numericKinds = ["i8", "u8", "i16", "u16", "i32", "u32", "i64", "u64", "f32", "f64"];
const scalarType = (dtype) => dtype === "f64" ? "number" : { scalar: dtype };

function numericLiteral(dtype, raw) {
  const value = raw.trim();
  const bits = Number(dtype.slice(1));
  let valid;
  if (dtype.startsWith("f")) {
    valid = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?$/i.test(value)
      && Number.isFinite(bits === 32 ? Math.fround(Number(value)) : Number(value));
  } else {
    const signed = dtype.startsWith("i");
    const limit = 1n << BigInt(bits - Number(signed));
    valid = /^[+-]?\d+$/.test(value) && value.length <= 128
      && BigInt(value) >= (signed ? -limit : 0n) && BigInt(value) < limit;
  }
  if (!valid) throw Error(dtype + t(" の範囲・書式を確認してください", " range or format error"));
  return { dtype, value };
}

const isByteVector = value => value?.dtype === "u8" && Array.isArray(value.values);

function byteVectorLiteral(raw) {
  if (raw.length > 8388608 || new TextEncoder().encode(raw).length > 8388608) throw Error("> 8 MiB");
  // Reject fractions before JSON can round e.g. 255.00000000000001 to 255.
  let values;
  if (!/[.eE]/.test(raw)) {
    try { values = JSON.parse(raw); } catch { /* Show the byte format below. */ }
  }
  if (!Array.isArray(values) || values.length > 1000000 ||
      !values.every(x => typeof x === "string" || (Number.isInteger(x) && x >= 0 && x <= 255)))
    throw Error(t("0～255 の整数配列を指定してください（最大100万件）。",
      "Enter an array of integers from 0 to 255 (up to 1,000,000 entries)."));
  return { dtype: "u8", values: values.map(x => typeof x === "number" ? String(x) : numericLiteral("u8", x).value) };
}

// Mirror TYP-023 for the editor's generated subgraph port declarations.
// Test all inputs at once. Pairwise promotion can discard a narrower common float.
function promotedType(...inputs) {
  const types = inputs.map(x => x === "number" ? "f64" : x.scalar);
  function fits(target, source) {
    if (target === source) return true;
    const width = Number(source.slice(1));
    if (target === "f64") return width <= 32;
    if (target === "f32") return width <= 16;
    if (source.startsWith("f")) return false;
    const bits = Number(target.slice(1));
    return target[0] === source[0] ? bits >= width : target[0] === "i" && bits > width;
  }
  const kind = numericKinds.find(k => types.every(s => s && fits(k, s)));
  if (!kind) throw Error(t("数値変換を指定してください", "Specify a numeric cast"));
  return scalarType(kind);
}

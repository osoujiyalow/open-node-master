// TIM-006. Convert the integral UTC second only. Nanoseconds never pass
// through the millisecond precision or floating-point rounding of Date.
function formatZonedTimestamp(stamp, zone, format) {
  const {seconds, nanos} = stamp ?? {};
  if (typeof seconds !== "string" || seconds.length > 20 || !/^-?\d+$/.test(seconds) ||
      Math.abs(Number(seconds)) > 8640000000000 || !Number.isInteger(nanos) ||
      nanos < 0 || nanos >= 1000000000)
    throw Error(t("時刻が範囲外です。", "Timestamp is out of range."));
  if (typeof format !== "string" || !format || format.length > 8192)
    throw Error(t("書式は1～4096文字で指定してください。", "Use 1 to 4096 characters for the format."));
  const chars = Array.from(format);
  if (chars.length > 4096 || chars.some(c => /^[\uD800-\uDFFF]$/.test(c)))
    throw Error(t("書式は1～4096文字で指定してください。", "Use 1 to 4096 characters for the format."));

  const badZone = t("地域IDを確認してください。", "Check the time zone ID.");
  if (typeof zone !== "string" || zone.length > 255 || !/^[A-Za-z][A-Za-z0-9_+./-]*$/.test(zone))
    throw Error(badZone);
  let parts;
  try {
    const formatter = new Intl.DateTimeFormat("en-US", {
      timeZone: zone, timeZoneName: "longOffset", calendar: "gregory",
      numberingSystem: "latn", hourCycle: "h23", era: "short", year: "numeric",
      month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit",
    });
    parts = Object.fromEntries(formatter.formatToParts(Number(seconds) * 1000)
      .map(({type, value}) => [type, value]));
  } catch {
    throw Error(badZone);
  }
  const offset = parts.timeZoneName === "GMT" ? "+00:00" : parts.timeZoneName?.match(/^GMT([+-]\d\d:\d\d(?::\d\d)?)$/)?.[1];
  if (!offset || !["AD", "BC"].includes(parts.era))
    throw Error(t("この環境で地域の日時を取得できません。", "This browser cannot determine the local date and offset."));
  // Gregorian year 1 BC corresponds to ISO year 0000.
  const year = parts.era === "BC" ? 1 - Number(parts.year) : Number(parts.year);
  const fields = {
    Y: year >= 0 && year <= 9999 ? String(year).padStart(4, "0")
      : (year < 0 ? "-" : "+") + String(Math.abs(year)).padStart(6, "0"),
    m: parts.month, d: parts.day, H: parts.hour, M: parts.minute, S: parts.second,
    N: String(nanos).padStart(9, "0"), z: offset, "%": "%",
  };
  // The format is scalar-indexed. A 4096-scalar pattern expands to at most
  // 2048 nine-digit nanosecond fields, without streaming partial results.
  let output = "";
  for (let i = 0; i < chars.length; i++) {
    if (chars[i] !== "%") {
      output += chars[i];
      continue;
    }
    const code = chars[i + 1] ?? "";
    if (!Object.hasOwn(fields, code))
      throw Error(t("不明な書式コード", "Unknown format code") + " %" + code +
        t("（位置 ", " (position ") + i + t("）", ")"));
    output += fields[code];
    i++;
  }
  return output;
}

function openTimeFormat(key, stamp) {
  if (composing || $("timeDialog")) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "timeDialog";
  dialog.setAttribute("aria-labelledby", "timeTitle");
  dialog.onclose = () => dialog.remove();
  const header = el(dialog, "div", undefined, "timeRow");
  el(header, "h2", t("地域別の日時", "Local date and time")).id = "timeTitle";
  button(header, t("閉じる", "Close"), () => dialog.close());
  el(dialog, "p", key + " · " + stamp.seconds + " s + " + stamp.nanos + " ns (Unix)");
  function field(id, caption, value) {
    const label = el(dialog, "label", caption);
    const input = el(dialog, "input");
    label.htmlFor = input.id = id;
    input.value = value;
    input.spellcheck = false;
    return input;
  }
  const zone = field("timeZone", t("地域 ID", "Time zone ID"), t("Asia/Tokyo", "UTC"));
  const zones = el(dialog, "datalist");
  zones.id = "timeZones";
  for (const name of ["UTC", "Asia/Tokyo", "Europe/London", "America/New_York", "Asia/Kolkata"])
    el(zones, "option").value = name;
  zone.setAttribute("list", zones.id);
  const pattern = field("timePattern", t("書式", "Format"), "%Y-%m-%d %H:%M:%S.%N %z");
  el(dialog, "small", t("%Y 年 · %m 月 · %d 日 · %H 時 · %M 分 · %S 秒 · %N ナノ秒 · %z UTC 時差 · %% パーセント",
    "%Y year · %m month · %d day · %H hour · %M minute · %S second · %N nanoseconds · %z UTC offset · %% percent"));
  const apply = button(dialog, t("変換", "Format"), update);
  apply.id = "timeApply";
  const error = el(dialog, "div");
  error.id = "timeError";
  error.setAttribute("role", "alert");
  const output = el(dialog, "output");
  output.id = "timeOutput";
  function clear() {
    output.textContent = error.textContent = "";
  }
  function update() {
    if (composing) return;
    clear();
    try {
      output.textContent = formatZonedTimestamp(stamp, zone.value, pattern.value);
    } catch (e) {
      error.textContent = e.message;
    }
  }
  for (const input of [zone, pattern]) {
    input.oninput = clear;
    input.onkeydown = e => {
      if (e.key === "Enter" && !e.isComposing && e.keyCode !== 229) update();
    };
  }
  dialog.showModal();
  update();
  zone.focus();
}

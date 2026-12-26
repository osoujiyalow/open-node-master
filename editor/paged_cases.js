// Keep unparsed drafts outside the DOM. A textarea normalizes CR and CRLF
// to LF, so compare to the original display even after leaving a page.
function pagedCaseRows(list, arms) {
  const limit = 100;
  function draft(original, value) {
    return {original, key:original, text:str(value)};
  }
  const rows = Object.entries(arms).map(([key, value]) => draft(key, value));
  const originals = new Map(rows.map(row => [row.original, row]));
  // After read(), follow the draft itself across renames and page changes.
  function follow(key) {
    const original = originals.get(key);
    return original && rows.includes(original) ? original.key : null;
  }
  const pager = el(list, "div", undefined, "casePager");
  const prev = button(pager, t("前へ", "Previous"), () => turn(-limit), "casePagePrev");
  const status = el(pager, "span", undefined, "casePageStatus");
  status.setAttribute("role", "status");
  status.tabIndex = -1;
  const next = button(pager, t("次へ", "Next"), () => turn(limit), "casePageNext");
  const page = el(list, "div", undefined, "casePageRows");
  let start = 0, visible = [];

  function capture() {
    for (const {row, key, value, readKey} of visible) {
      row.key = readKey();
      row.text = value.value;
    }
  }
  function draw(offset) {
    start = Math.min(offset, Math.floor(Math.max(0, rows.length - 1) / limit) * limit);
    const end = Math.min(rows.length, start + limit);
    prev.disabled = !start;
    next.disabled = end === rows.length;
    status.textContent = rows.length ? (start + 1) + "–" + end + " / " + rows.length : "0 / 0";
    page.replaceChildren();
    visible = [];
    for (let i = start; i < end; i++) {
      const row = rows[i];
      const line = el(page, "div", undefined, "row");
      const key = field("", row.original, true, line);
      const initial = key.value;
      if (row.key !== row.original) key.value = row.key;
      const readKey = () => key.value === initial ? row.original : key.value;
      key.className = "key";
      key.style.flex = "1";
      key.setAttribute("aria-label", t("キー", "Key"));
      key.oninput = () => {
        key.rows = key.value.includes("\n") ? 3 : 1;
        key.title = key.rows > 1 ? str(readKey()) : "";
      };
      key.oninput();
      const value = field("", row.text, false, line);
      value.className = "val";
      value.setAttribute("aria-label", t("出力値", "Output value"));
      visible.push({row, key, value, readKey});
      button(line, "×", () => {
        if (composing || line.parentNode !== page) return;
        capture();
        rows.splice(i, 1);
        draw(start);
        const following = page.children[Math.min(i - start, visible.length - 1)];
        (following?.querySelector("button") ?? status).focus({preventScroll:true});
      }).title = t("ケースを削除", "Remove case");
    }
  }
  function turn(delta) {
    if (composing || start + delta < 0 || start + delta >= rows.length) return;
    capture();
    draw(start + delta);
    const direction = delta < 0 ? prev : next;
    (direction.disabled ? status : direction).focus({preventScroll:true});
    pager.scrollIntoView({block:"start", inline:"nearest"});
  }
  function at(i) {
    if (composing || !Number.isInteger(i) || i < 0 || i >= rows.length) return;
    if (i < start || i >= start + visible.length) {
      capture();
      draw(i - i % limit);
    }
    return visible[i - start].key;
  }
  function add(key, value) {
    if (composing) return;
    const i = rows.push(draft(key, value)) - 1;
    return at(i);
  }
  function read(fallback) {
    if (composing) throw Error(t("変換を確定してください。", "Finish text composition."));
    capture();
    const seen = new Map();
    const entries = rows.map(({key, text, original}, i) => {
      if (seen.has(key)) {
        const first = seen.get(key);
        at(key === original && rows[first].original !== key ? first : i).focus();
        throw Error(t("重複キーを修正してください", "Duplicate key"));
      }
      seen.set(key, i);
      try {
        return [key, caseArmValue(text)];
      } catch (error) {
        at(i);
        visible[i - start].value.focus();
        throw error;
      }
    });
    let value;
    try {
      value = caseArmValue(fallback.value);
    } catch (error) {
      fallback.focus();
      throw error;
    }
    const result = Object.fromEntries(entries);
    checkCaseTypes(result, value);
    return {arms:result, default:value};
  }
  draw(0);
  return {add, read, at, follow};
}

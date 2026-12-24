// IDE-008. Only the presentation fields below are candidates for replacement.
function labelScopes(doc) {
  const scopes = new Map([["main", doc.graph.nodes]]);
  for (const d of doc.subgraphs ?? []) {
    const key = libraryKey(d);
    if (scopes.has(key))
      throw Error(t("サブグラフのIDと版が重複しています。", "Duplicate subgraph ID and version."));
    scopes.set(key, d.graph.nodes);
  }
  return scopes;
}

function labelParts(text) {
  const at = text.indexOf(" / ");
  if (at < 0 || at !== text.lastIndexOf(" / ")) return {shared:text};
  return {ja:text.slice(0, at), en:text.slice(at + 3)};
}

function labelBudget() {
  let remaining = 8 * 1024 * 1024;
  const encoder = new TextEncoder();
  function size(text) {
    if (text.length > 8 * 1024 * 1024) throw limit();
    return encoder.encode(text).length;
  }
  function limit() {
    return Error(t("変更は合計8 MiB、1万件までです。", "Changes are limited to 8 MiB and 10,000 entries."));
  }
  return {size, limit, spend(bytes) {
    if (bytes > remaining) throw limit();
    remaining -= bytes;
  }};
}

function planLabels(documents, query, replacement, mode, locales) {
  if (typeof query !== "string" || !query)
    throw Error(t("検索語を入力してください。", "Enter a search term."));
  if (typeof replacement !== "string" || !["partial", "whole"].includes(mode) ||
      !(locales instanceof Set) || !locales.size ||
      [...locales].some(key => !["ja", "en", "shared"].includes(key)))
    throw Error(t("置換文字列、言語、検索方式を確認してください。",
      "Check the replacement text, languages and match mode."));
  if (query === replacement) return [];
  const rows = [], budget = labelBudget();
  const delta = budget.size(replacement) - budget.size(query);
  const space = /\p{White_Space}/u;
  // Prefix fallback preserves overlapping candidates when a whole-item
  // boundary fails, without rescanning long repeated prefixes on the UI thread.
  const prefix = new Uint32Array(query.length);
  for (let i = 1, j = 0; i < query.length; i++) {
    while (j && query[i] !== query[j]) j = prefix[j-1];
    if (query[i] === query[j]) j++;
    prefix[i] = j;
  }
  function matches(text, visit) {
    if (query.length > text.length) return;
    for (let i = 0, j = 0; i < text.length; i++) {
      while (j && text[i] !== query[j]) j = prefix[j-1];
      if (text[i] === query[j]) j++;
      if (j !== query.length) continue;
      const end = i+1, start = end-j;
      if (mode === "whole" && ((start && !space.test(text[start-1])) ||
          (end < text.length && !space.test(text[end])))) {
        j = prefix[j-1];
        continue;
      }
      visit(start);
      j = 0;
    }
  }
  function replace(before) {
    // Count first, so a long replacement repeated many times cannot allocate
    // a giant preview. Never interpret $&, $1 or other replacement patterns.
    let count = 0;
    matches(before, () => count++);
    if (!count) return;
    if (rows.length >= 10000) throw budget.limit();
    budget.spend(budget.size(before) + count * delta);
    const chunks = [], batch = [];
    let last = 0;
    matches(before, i => {
      batch.push(before.slice(last, i), replacement);
      last = i + query.length;
      if (batch.length >= 4096) {
        chunks.push(batch.join(""));
        batch.length = 0;
      }
    });
    chunks.push(batch.join(""), before.slice(last));
    return chunks.join("");
  }
  documents.forEach((doc, documentIndex) => {
    for (const [scope, nodes] of labelScopes(doc)) {
      function scan(items, kind) {
        if (!Array.isArray(items)) return;
        items.forEach((item, index) => {
          const original = kind === "note" ? item?.text : item?.label;
          if (typeof original !== "string" || !original) return;
          for (const [locale, before] of Object.entries(labelParts(original))) {
            if (!locales.has(locale)) continue;
            const after = replace(before);
            if (after !== undefined)
              rows.push({documentIndex, scope, id:item.id, index, kind, locale, before, after, original});
          }
        });
      }
      scan(nodes, "label");
      scan(doc.layout?.annotations?.[scope], "note");
    }
  });
  return rows;
}

function applyLabels(documents, selectedRows) {
  const stale = () => Error(t("表示内容が変わりました。再検索してください。",
    "The text changed. Search again."));
  const budget = labelBudget();
  if (selectedRows.length > 10000) throw budget.limit();
  const result = documents.map(doc => structuredClone(doc));
  const scopes = result.map(labelScopes);
  const changes = new Map();
  for (const row of selectedRows) {
    const {documentIndex, scope, id, index, kind, locale, before, after, original} = row;
    if (!Number.isInteger(documentIndex) || !scopes[documentIndex]?.has(scope) ||
        !Number.isInteger(index) || !["label", "note"].includes(kind) ||
        typeof original !== "string" || typeof after !== "string") throw stale();
    const list = kind === "label" ? scopes[documentIndex].get(scope)
      : result[documentIndex].layout?.annotations?.[scope];
    const field = kind === "label" ? "label" : "text";
    const item = Array.isArray(list) && list[index];
    if (!item || item.id !== id || item[field] !== original) throw stale();
    if (!changes.has(item)) changes.set(item, {field, parts:labelParts(original), selected:new Set()});
    const {parts, selected} = changes.get(item);
    if (!Object.hasOwn(parts, locale) || parts[locale] !== before || selected.has(locale)) throw stale();
    budget.spend(budget.size(after));
    selected.add(locale);
    parts[locale] = after;
  }

  // Multiple separators also denote a shared label. Do not accept a
  // replacement that silently introduces extra ambiguous separators.
  const separators = value => {
    let count = 0;
    for (let i = value.indexOf(" / "); i >= 0; i = value.indexOf(" / ", i + 1)) count++;
    return count;
  };
  for (const [item, {field, parts, selected}] of changes) {
    const text = parts.shared ?? (parts.ja + " / " + parts.en);
    // Joining can create a delimiter spanning the replacement boundary.
    const check = labelParts(text);
    if (Object.keys(parts).some(key => check[key] !== parts[key]) ||
        (parts.shared !== undefined && separators(text) > separators(item[field])))
      throw Error(t("置換後の日英区切り「 / 」が曖昧です。", "Ambiguous language separator “ / ” after replacement."));
    if (field === "text" && [...selected].some(locale => !parts[locale].trim()))
      throw Error(t("注釈を空にはできません。", "Annotation text cannot be blank."));
    item[field] = text;
  }
  return result;
}

// Normalization is confined to palette queries. Never fold case keys.
function paletteQuery(text) {
  return text.normalize("NFKC").trim().toLowerCase().replace(/\s+/gu, " ");
}
function paletteMatches(k, query) {
  if (paletteQuery(items.get(k).line + " " + title(k)).includes(query)) return true;
  if (k !== "case" && k !== "text_branch") return false;
  const structure = "ケース".includes(query) || query === "case" || query === "cases" ||
    query === "ケース構造" || query === "文字列ケース" || query === "text case structure" ||
    (query.startsWith("ケース") && "ケースストラクチャー".startsWith(query.replace(" ", ""))) ||
    (query.startsWith("case ") && "case structure".startsWith(query));
  return structure || (k === "text_branch" &&
    ["配線済みの例", "wired example"].some(label => label.includes(query)));
}
function paletteCaption(button, k) {
  const name = el(button, "span", title(k));
  if (k === "text_branch") el(name, "small", t("配線済みの例", "Wired example"), "wiredExample");
}

// The canvas menu owns dismissal and translates the click into graph coordinates.
function diagramPalette(menu, insert, close, region = null) {
  const owner = current();
  const palette = el(menu, "div");
  palette.id = "diagramPalette";
  if (region) palette.dataset.region = region.id;
  const caption = region ? t("枠内に追加", "Add inside") :
    t("関数とストラクチャー", "Functions & structures");
  const label = el(palette, "label", caption);
  const search = el(palette, "input");
  label.htmlFor = search.id = "diagramSearch";
  search.type = "search";
  search.autocomplete = "off";
  search.spellcheck = false;
  search.placeholder = t("名前・分類・機能 ID で検索", "Search names, categories or IDs");
  const drawing = el(palette, "div");
  drawing.id = "drawLoopActions";
  if (!region && nodes().length && !job && !dbg.worker) {
    for (const [kind, caption, hint] of [
      ["for_loop", t("For で囲む", "Draw For loop"), t("For ループの範囲を描く", "Draw a For loop around nodes")],
      ["while_loop", t("While で囲む", "Draw While loop"), t("While ループの範囲を描く", "Draw a While loop around nodes")],
      ["sequence", t("順次領域で囲む", "Draw sequence"), t("順次領域の範囲を描く", "Draw a sequence around nodes")],
      ["branch", t("ケース分岐で囲む", "Draw case"), t("真偽値・文字列で分岐する範囲を描く", "Draw a Boolean or text case structure")],
    ]) {
      const b = button(drawing, caption, () => {
        if (!b.isConnected || menu.hidden || composing || current() !== owner) return;
        close();
        armLoopDrawing(kind);
      });
      b.type = "button";
      b.title = hint;
      b.dataset.drawLoop = kind;
      b.setAttribute("role", "menuitem");
    }
  }
  const results = el(palette, "div");
  results.id = "diagramResults";
  search.setAttribute("aria-controls", results.id);

  // Keep common diagram operations in reach without maintaining a second catalog.
  const priority = ["constant", "for_loop", "add"];
  const rank = ([, , , keys]) => {
    const members = keys.split(" ");
    const index = priority.findIndex(k => members.includes(k));
    return index < 0 ? priority.length : index;
  };
  const ordered = [...groups].sort((a, b) => rank(a) - rank(b));


  // Keep arithmetic visible beside constants on first open. Preserve
  // the catalog's actual categories for search and the inner palettes.
  const basics = new Set(["add", "subtract"]);
  const initial = ordered.map(([ja, english, color, keys]) => {
    const members = keys.split(" ");
    const visible = members.includes("constant") ? [...members, ...basics] :
      members.filter(k => !basics.has(k));
    return [ja, english, color, visible.join(" ")];
  });

  function filter() {
    if (composing || !palette.isConnected) return;
    const query = paletteQuery(search.value);
    for (const b of drawing.children) {
      b.hidden = !!query && !paletteQuery(b.textContent + " " + b.title).includes(query) &&
        !paletteMatches(b.dataset.drawLoop, query) &&
        !(b.dataset.drawLoop === "branch" && paletteMatches("case", query)) &&
        !paletteQuery(!b.dataset.drawLoop.endsWith("_loop") ? "ストラクチャー draw structures" :
          "ループ ストラクチャー draw loop structures").includes(query);
      b.disabled = b.hidden;
    }
    results.replaceChildren();
    results.scrollTop = 0;
    for (const [ja, english, , keys] of (query || region ? ordered : initial)) {
      const category = paletteQuery(ja + " " + english);
      const hits = keys.split(" ").filter(k =>
        (!region || k === "constant" || loopTargetTypes({op:k})) &&
        (category.includes(query) || paletteMatches(k, query))
      );
      if (!hits.length) continue;
      const group = el(results, "div");
      group.setAttribute("role", "group");
      group.setAttribute("aria-label", t(ja, english));
      el(group, "h4", t(ja, english));
      for (const k of hits) {
        const b = button(group, "", () => {
          if (!b.isConnected || menu.hidden || composing) return;
          close();
          if (current() !== owner || wire || drag || $("caseFrame") ||
              !diagramActive() || document.querySelector("dialog[open]")) return;
          insert(k);
        });
        b.dataset.paletteKey = k;
        b.setAttribute("role", "menuitem");
        b.title = items.get(k).line;
        icon(b, k);
        b.firstElementChild.setAttribute("aria-hidden", "true");
        paletteCaption(b, k);
      }
    }
    if (!results.childElementCount && !drawing.querySelector("button:not([hidden])"))
      el(results, "p", t("一致する項目がありません", "No matches")).setAttribute("role", "status");
  }
  search.oninput = e => { if (!e.isComposing) filter(); };
  search.addEventListener("compositionend", () => queueMicrotask(filter));
  search.onkeydown = e => {
    if (!search.isConnected || menu.hidden || composing || e.isComposing ||
        e.keyCode === 229 || e.defaultPrevented ||
        e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
    if (!["Enter", "ArrowUp", "ArrowDown", "Escape"].includes(e.key)) return;
    e.preventDefault();
    if (e.key === "Escape") return close();
    const hits = [...results.querySelectorAll("button"), ...drawing.querySelectorAll("button:not([hidden])")];
    if (e.key === "Enter") {
      if (!e.repeat && search.value.trim()) hits[0]?.click();
    } else {
      hits[e.key === "ArrowUp" ? hits.length - 1 : 0]?.focus();
    }
  };
  filter();
}

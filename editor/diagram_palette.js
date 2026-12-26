// The canvas menu owns dismissal and translates the click into graph coordinates.
function diagramPalette(menu, insert, close) {
  const owner = current();
  const palette = el(menu, "div");
  palette.id = "diagramPalette";
  const caption = t("関数とストラクチャー", "Functions & structures");
  const label = el(palette, "label", caption);
  const search = el(palette, "input");
  label.htmlFor = search.id = "diagramSearch";
  search.type = "search";
  search.autocomplete = "off";
  search.spellcheck = false;
  search.placeholder = t("名前・分類・機能 ID で検索", "Search names, categories or IDs");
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
  const fold = text => text.normalize("NFKC").toLowerCase();

  function filter() {
    if (composing || !palette.isConnected) return;
    const query = fold(search.value.trim());
    results.replaceChildren();
    results.scrollTop = 0;
    for (const [ja, english, , keys] of ordered) {
      const category = fold(ja + " " + english);
      const hits = keys.split(" ").filter(k =>
        category.includes(query) ||
        fold(items.get(k).line + " " + title(k)).includes(query) ||
        (k === "case" && "ケース".includes(query))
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
              !$("dashboard").hidden || document.querySelector("dialog[open]")) return;
          insert(k);
        });
        b.dataset.paletteKey = k;
        b.setAttribute("role", "menuitem");
        b.title = items.get(k).line;
        icon(b, k);
        b.firstElementChild.setAttribute("aria-hidden", "true");
        el(b, "span", title(k));
      }
    }
    if (!results.childElementCount)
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
    const hits = results.querySelectorAll("button");
    if (e.key === "Enter") {
      if (!e.repeat && search.value.trim()) hits[0]?.click();
    } else {
      hits[e.key === "ArrowUp" ? hits.length - 1 : 0]?.focus();
    }
  };
  filter();
}

// The front panel always represents Main. Never add terminals to a hidden
// subgraph, rebuild a composing field, or interrupt a worker to insert a node.
(() => {
  const root = $("dashboard");
  root.tabIndex = 0;
  root.setAttribute("aria-haspopup", "menu");
  root.setAttribute("aria-keyshortcuts", "Shift+F10");
  const blank = target => target === root ||
    target.matches(".dash-body, .dash-inputs, .dash-outputs, .dash-grid");
  const editable = () => !root.hidden && !scope && !$("caseFrame") && !composing &&
    !job && !dbg.worker && !wire && !drag && !document.querySelector("dialog[open]");
  const close = () => $("panelPalette")?.remove();

  // Fill visible columns top to bottom, controls from the left and
  // indicators from the right. If full, continue below the shortest column.
  function terminalPosition(indicator) {
    const map = viewPositions();
    const occupied = nodes().map(n => {
      const {x, y} = map.get(n.id);
      return {x, y, right:x + viewWidth(n), bottom:y + viewHeight(n)};
    }).sort((a, b) => a.y - b.y);
    const left = (24 - dx) / scale, top = (24 - dy) / scale;
    const right = Math.max(left, ($("canvas").clientWidth - 24 - dx) / scale - 174);
    const bottom = ($("canvas").clientHeight - 24 - dy) / scale;
    let best;
    for (let i = 0; i <= Math.floor((right - left) / 222); i++) {
      let x = indicator ? right - i * 222 : left + i * 222;
      const pivot = expandedLoop && map.get(expandedLoop.id);
      if (pivot && x >= pivot.x + 174 && x < pivot.x + viewWidth(expandedLoop))
        x = pivot.x;
      let y = top;
      for (const box of occupied) {
        if (y + 92 + 24 <= box.y) break;
        if (x + 174 + 24 > box.x && x < box.right + 24) y = Math.max(y, box.bottom + 24);
      }
      if (y + 92 <= bottom) return {x, y};
      if (!best || y < best.y) best = {x, y};
    }
    return best;
  }

  function open(x, y, point) {
    close();
    const owner = project;
    // dashboard() replaces its children on every refresh, invalidating the
    // menu along with its document, language, draft controls and run state.
    const menu = el(root, "div");
    menu.id = "panelPalette";
    menu.setAttribute("role", "menu");
    menu.setAttribute("aria-label", t("制御器と表示器", "Controls and indicators"));

    function group(label) {
      const section = el(menu, "div");
      section.setAttribute("role", "group");
      section.setAttribute("aria-label", label);
      el(section, "h4", label);
      return section;
    }
    function item(section, key, glyph, label, value) {
      const indicator = key === "display";
      const kind = value === undefined ? key : "constant";
      const b = button(section, "", () => {
        if (!b.isConnected || owner !== project || !editable()) return;
        close();
        // Route through the existing ID, layout, undo and recovery transaction.
        // Keep draft values pending. Only the new node belongs to this edit.
        const count = nodes().length;
        const {x, y} = terminalPosition(indicator);
        add(kind, x, y, undefined, value, point);
        if (nodes().length !== count + 1) return;
        const id = nodes().at(-1).id;
        const page = indicator ? "outputs" : "inputs";
        root.querySelector('.panelTabs [data-page="' + page + '"]')?.click();
        const target = indicator
          ? root.querySelector('[data-output="' + CSS.escape(id) + '"]')
          : dashboardFields.find(entry => entry.node.id === id)?.field;
        if (!target) return;
        if (indicator) target.tabIndex = -1;
        target.focus({preventScroll:true});
        target.scrollIntoView({block:"nearest"});
      });
      b.type = "button";
      b.dataset.panelKey = key;
      b.setAttribute("role", "menuitem");
      el(b, "i", glyph).setAttribute("aria-hidden", "true");
      el(b, "span", label);
    }

    const inputs = group(t("制御器", "Controls"));
    item(inputs, "number", "123", t("数値", "Number"), 0);
    item(inputs, "boolean", "T/F", t("真偽値", "Boolean"), false);
    item(inputs, "text", "Ab", t("文字列", "Text"), "");
    item(inputs, "array", "[1]", t("数値配列", "Numeric array"), [0]);
    item(inputs, "enum_select", "▾", t("列挙", "Enum"));
    item(inputs, "bool_tensor", "[T]", t("真偽値配列", "Boolean array"));
    item(inputs, "rng_state", "↻", t("乱数状態", "RNG state"));
    const outputs = group(t("表示器", "Indicators"));
    item(outputs, "display", "▣", t("表示（配線した値の型に対応）", "Display (type from wire)"));
    el(menu, "small", t("端子はメインに追加されます。配線図で接続してください。",
      "Terminals are added to Main. Connect them on the diagram."));

    const buttons = [...menu.querySelectorAll("button")];
    menu.onkeydown = e => {
      if (composing || e.isComposing || e.keyCode === 229 || e.defaultPrevented ||
          e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
      if (e.key === "Escape") {
        e.preventDefault();
        close();
        root.focus({preventScroll:true});
        return;
      }
      const index = buttons.indexOf(document.activeElement);
      const next = {
        ArrowDown:index + 1, ArrowUp:index - 1, ArrowLeft:index - 1, ArrowRight:index + 1,
        Home:0, End:buttons.length - 1,
      }[e.key];
      if (Number.isInteger(next)) {
        e.preventDefault();
        buttons[(next + buttons.length) % buttons.length].focus();
      }
    };
    menu.style.left = Math.max(6, Math.min(x, innerWidth - menu.offsetWidth - 6)) + "px";
    menu.style.top = Math.max(6, Math.min(y, innerHeight - menu.offsetHeight - 6)) + "px";
    buttons[0].focus({preventScroll:true});
  }

  // A secondary press can blur an IME field before contextmenu fires.
  let composingPress = false;
  root.addEventListener("pointerdown", e => {
    composingPress = e.button === 2 && composing;
  }, true);
  root.addEventListener("contextmenu", e => {
    const blocked = composingPress;
    composingPress = false;
    if (e.defaultPrevented || !blank(e.target) || blocked || !editable()) return;
    e.preventDefault();
    open(e.clientX, e.clientY, panelPlacement(root, e));
  });
  root.addEventListener("keydown", e => {
    if (e.defaultPrevented || !blank(e.target) || e.isComposing || e.keyCode === 229 ||
        e.ctrlKey || e.metaKey || e.altKey || !editable() ||
        !(e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey))) return;
    e.preventDefault();
    if (e.repeat) return;
    const box = root.querySelector(".dash-body").getBoundingClientRect();
    open(box.left + 16, box.top + 12);
  });
  function outside(e) {
    const menu = $("panelPalette");
    if (menu && !menu.contains(e.target)) close();
  }
  document.addEventListener("pointerdown", outside, true);
  document.addEventListener("focusin", outside, true);
  root.addEventListener("scroll", outside, true);
  window.addEventListener("blur", close);
  window.addEventListener("resize", close);
})();

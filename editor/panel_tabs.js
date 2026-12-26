// UI-011. Only visibility and tab metadata change. Keep the original controls,
// draft text, validation messages and event handlers alive across switches.
let nextPanelTab = 0;
function panelTabs(parent, pages, initial, onSelect) {
  const entries = new Map();
  const elements = new Set();
  const unknown = () => Error(t("指定されたページがありません。", "Unknown page ID."));
  for (const {id, label, element} of pages) {
    if (typeof id !== "string" || !id || entries.has(id) ||
        !(element instanceof HTMLElement) || elements.has(element))
      throw Error(t("各ページに固有のIDと表示領域が必要です。",
        "Each page needs a unique ID and panel."));
    entries.set(id, {id, label, element});
    elements.add(element);
  }
  const ordered = [...entries.values()];
  let selected = ordered.length ? initial ?? ordered[0].id : null;
  if (ordered.length && !entries.has(selected)) throw unknown();

  let destroyed = false;
  const list = el(parent, "div", undefined, "panelTabs");
  list.setAttribute("role", "tablist");
  list.setAttribute("aria-label", t("操作パネルのページ", "Front panel pages"));
  list.hidden = !ordered.length;
  function apply(page, active) {
    page.tab.setAttribute("aria-selected", String(active));
    page.tab.tabIndex = active ? 0 : -1;
    page.element.hidden = !active;
  }
  function select(id) {
    if (!entries.has(id)) throw unknown();
    if (destroyed || composing || id === selected) return;
    apply(entries.get(selected), false);
    selected = id;
    apply(entries.get(id), true);
    onSelect?.(id);
  }
  ordered.forEach((page, i) => {
    const {id, label, element} = page;
    const attrs = ["id", "role", "aria-labelledby", "aria-hidden", "tabindex"];
    page.saved = attrs.map(key => [key, element.getAttribute(key)]);
    const tab = page.tab = el(list, "button", label);
    tab.type = "button";
    tab.dataset.page = id;
    let prefix;
    do { prefix = "onmPanelTab" + ++nextPanelTab; }
    while (document.getElementById(prefix) || document.getElementById(prefix + "Page"));
    tab.id = prefix;
    if (!element.id) element.id = prefix + "Page";
    tab.setAttribute("role", "tab");
    tab.setAttribute("aria-controls", element.id);
    element.setAttribute("role", "tabpanel");
    element.setAttribute("aria-labelledby", tab.id);
    element.removeAttribute("aria-hidden");
    if (!element.hasAttribute("tabindex")) element.tabIndex = 0;
    apply(page, id === selected);
    tab.onclick = () => select(id);
    tab.onkeydown = event => {
      if (destroyed || composing || event.isComposing || event.keyCode === 229 ||
          event.defaultPrevented || event.altKey || event.metaKey || event.ctrlKey) return;
      const n = ordered.length;
      let target;
      switch (event.key) {
        case "ArrowLeft": target = (i + n - 1) % n; break;
        case "ArrowRight": target = (i + 1) % n; break;
        case "Home": target = 0; break;
        case "End": target = n - 1; break;
        default: return;
      }
      event.preventDefault();
      select(ordered[target].id);
      if (!destroyed) ordered[target].tab.focus();
    };
  });

  function destroy() {
    if (destroyed) return;
    destroyed = true;
    list.remove();
    for (const {element, saved} of ordered) {
      element.hidden = false;
      for (const [key, original] of saved) {
        if (original === null) element.removeAttribute(key);
        else element.setAttribute(key, original);
      }
    }
    selected = null;
  }
  return {select, get selected() { return selected; }, destroy};
}

const panelLayouts = new WeakMap();
function addPanelTabs(toolbar, body, inputs, outputs) {
  const layout = panelLayouts.get(project) ?? {
    tabbed:false, page:"inputs", free:useFreePanel(),
  };
  panelLayouts.set(project, layout);
  const pages = [
    {id:"inputs", label:t("入力", "Inputs"), element:inputs},
    {id:"outputs", label:t("出力", "Outputs"), element:outputs},
  ];
  const bar = el(body.parentNode, "div", undefined, "panelTabBar");
  body.before(bar);
  let tabs;
  const toggle = button(toolbar, t("タブ表示", "Tabs"), () => {
    if (composing || !toggle.isConnected) return;
    layout.free = false;
    layout.tabbed = !layout.tabbed;
    update();
  });
  toggle.id = "dashTabs";
  const free = button(toolbar, t("自由配置", "Free layout"), () => {
    if (composing || !free.isConnected) return;
    layout.tabbed = false;
    layout.free = !layout.free;
    update();
  });
  free.id = "dashFree";
  free.title = t("空白を右クリックして部品を配置", "Right-click a blank area to place a control or indicator");
  const heading = outputs.querySelector("h3");
  const status = heading.querySelector('[role="status"]');
  function update() {
    rememberPanelViewport(body);
    free.setAttribute("aria-pressed", String(layout.free));
    body.classList.toggle("freePanel", layout.free);
    (layout.free ? toolbar : heading).append(status);
    toggle.setAttribute("aria-pressed", String(layout.tabbed));
    body.classList.toggle("tabbed", layout.tabbed);
    bar.hidden = !layout.tabbed;
    if (layout.tabbed) {
      tabs = panelTabs(bar, pages, layout.page, id => { layout.page = id; });
    } else {
      tabs?.destroy();
      tabs = null;
      if (layout.free) {
        positionPanelCards(body);
        restorePanelViewport(body);
      }
    }
  }
  update();
}

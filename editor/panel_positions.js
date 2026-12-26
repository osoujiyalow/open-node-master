// Panel and diagram coordinates are independent. Reserve a 16 px gutter
// around each 288 x 208 card even when its contents are collapsed.
const panelCell = {w:304, h:224};
const panelMap = value => !!value && typeof value === "object" && !Array.isArray(value);
const panelPointValid = p => panelMap(p) && [p.x,p.y].every(
  v => Number.isSafeInteger(v) && v >= 0 && v <= 1000000);
const panelCards = body => [...body.querySelectorAll(".dash-field[data-input], .dash-card[data-output]")];
const panelId = card => card.dataset.input ?? card.dataset.output;

function useFreePanel() {
  const saved = project.layout?.panelPositions?.main;
  return !project.graph.nodes.length || (panelMap(saved) && project.graph.nodes.some(
    n => Object.hasOwn(saved, n.id) && panelPointValid(saved[n.id])));
}

function savePanelPosition(id, point) {
  const {panelPositions:data = {}} = project.layout;
  const main = data?.main === undefined ? {} : data.main;
  if (!panelMap(data) || !panelMap(main) || !panelPointValid(point))
    throw Error(t("操作パネルの配置情報を確認してください。", "Check the front panel layout."));
  const previous = Object.hasOwn(main, id) ? main[id] : undefined;
  if (previous !== undefined && !panelMap(previous))
    throw Error(t("部品の配置情報を確認してください。", "Check the control position."));
  // Pin the other automatic cards in the same transaction. Removing this
  // card from the automatic sequence must not shift every later control.
  const placed = {...main, [id]:{...previous, ...point}};
  const body = $("dashboard").querySelector(".freePanel");
  if (body && body.panelOwner === project) {
    const counts = new Map();
    for (const n of project.graph.nodes) counts.set(n.id, (counts.get(n.id) || 0) + 1);
    for (const card of panelCards(body)) {
      const key = panelId(card);
      if (!key || key === id || counts.get(key) !== 1) continue;
      // Keep collision-displaced cards where the user sees them. Preserve
      // unknown metadata and leave unreadable legacy entries untouched.
      const entry = Object.hasOwn(placed, key) ? placed[key] : undefined;
      if (entry !== undefined && !panelPointValid(entry)) continue;
      const current = {x:card.offsetLeft, y:card.offsetTop};
      if (entry?.x === current.x && entry?.y === current.y) continue;
      if (panelPointValid(current)) Object.defineProperty(placed, key,
        {value:{...entry, ...current}, configurable:true, enumerable:true, writable:true});
    }
  }
  project.layout.panelPositions = {...data, main:placed};
}

function prunePanelPositions(old) {
  const saved = project.layout?.panelPositions?.main;
  if (!panelMap(saved)) return;
  const live = new Set(project.graph.nodes.map(n => n.id));
  for (const n of old.graph.nodes) {
    if (!live.has(n.id) && Object.hasOwn(saved, n.id) && panelPointValid(saved[n.id]))
      delete saved[n.id];
  }
}

function panelSlot(start, occupied) {
  const {w, h} = panelCell;
  const {x} = start;
  let y = start.y;
  // Occupied slots are sorted vertically. Skip over each collision once.
  for (const p of occupied) {
    if (p.y >= y + h) break;
    if (Math.abs(p.x - x) < w && p.y + h > y)
      y = Math.ceil((p.y + h) / 16) * 16;
  }
  return {x, y};
}

function panelPlacement(root, event) {
  const body = root.querySelector(".freePanel");
  if (!body) return;
  const rect = body.getBoundingClientRect();
  const snap = v => Math.max(0, Math.round(v / 16) * 16);
  const start = {
    x:snap(event.clientX - rect.left + body.scrollLeft),
    y:snap(event.clientY - rect.top + body.scrollTop),
  };
  const occupied = panelCards(body).map(c => ({x:c.offsetLeft, y:c.offsetTop}));
  return panelSlot(start, occupied.sort((a,b) => a.y - b.y));
}

function positionPanelCards(body) {
  const saved = project.layout?.panelPositions?.main;
  const cards = panelCards(body);
  const terminals = new Map(project.graph.nodes.map(n => [n.id, n]));
  const counts = new Map();
  for (const card of cards) counts.set(panelId(card), (counts.get(panelId(card)) || 0) + 1);
  const occupied = [];
  function place(card, start) {
    const p = panelSlot(start, occupied);
    card.style.setProperty("--panel-x", p.x + "px");
    card.style.setProperty("--panel-y", p.y + "px");
    const next = occupied.findIndex(b => b.y > p.y);
    occupied.splice(next < 0 ? occupied.length : next, 0, p);
  }
  // Saved points take priority over automatic placement. Rendering never
  // modifies the document, including when loading an overlapping draft.
  const auto = [];
  for (const card of cards) {
    const id = panelId(card);
    if (id && counts.get(id) === 1 && terminals.has(id)) bindPanelMove(card, terminals.get(id));
    const p = panelMap(saved) && Object.hasOwn(saved, id) && saved[id];
    if (id && counts.get(id) === 1 && panelPointValid(p)) place(card, p);
    else auto.push(card);
  }
  const cols = Math.max(1, Math.floor((body.clientWidth - 16) / panelCell.w));
  auto.forEach((card, i) => place(card, {x:16 + i % cols * panelCell.w, y:16}));
}

// The same document has independent full and paired scroll ranges.
// The first visit to either layout inherits the other view when possible.
function rememberPanelViewport(body) {
  if (!body?.classList.contains("freePanel") || body.panelOwner !== project ||
      !body.clientWidth || !body.clientHeight) return;
  const layout = panelLayouts.get(project);
  if (layout) layout[splitView() ? "pairedView" : "fullView"] = [body.scrollLeft, body.scrollTop];
}

function restorePanelViewport(body) {
  const {pairedView, fullView} = panelLayouts.get(project);
  const point = splitView() ? pairedView ?? fullView : fullView ?? pairedView;
  if (point) body.scrollTo(...point);
}

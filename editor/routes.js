// ED-018. Endpoint tuples keep fan-out and repeated inputs distinct.
// The tuple is an opaque JSON key. IDs may contain separators or quotes.
function routePath(edge, source, target, index, x, y, u, v, src, dst) {
  edge.dataset.inputIndex = index;
  const points = wirePoints(source, target, index);
  if (!points.length) return orthogonalPath(x, y, u, v, src, dst);
  const via = points.map(p => "L" + p.x + " " + p.y).join(" ");
  edge.setAttribute("d", "M" + x + " " + y + " " + via + " L" + u + " " + v);
  edge.classList.add("routed");
}

function wirePoints(source, target, index) {
  const points = project.layout.wireRoutes?.[layoutKey()]?.[str([source, target, index])];
  return Array.isArray(points) &&
    points.every(p => Number.isFinite(p?.x) && Number.isFinite(p?.y)) ? points : [];
}

function storeWirePoints(key, edge, points) {
  const all = { ...project.layout.wireRoutes };
  const routes = { ...all[key] };
  if (points.length) routes[edge] = points;
  else delete routes[edge];
  if (Object.keys(routes).length) all[key] = routes;
  else delete all[key];
  if (Object.keys(all).length) project.layout.wireRoutes = all;
  else delete project.layout.wireRoutes;
}

// Copy only wires entirely inside a selection. A duplicate follows its cards'
// offset. Extracted wires move to the new graph and retain canvas coordinates.
function copyWireRoutes(originals, key, mapping, offset = 0, layout = project.layout) {
  const all = layout.wireRoutes;
  if (!all?.[layoutKey()]) return false;
  const routes = {};
  for (const n of originals) {
    for (const [index, source] of (n.inputs || []).entries()) {
      if (!mapping.has(source)) continue;
      const points = wirePoints(source, n.id, index);
      if (!points.length) continue;
      const edge = str([mapping.get(source), mapping.get(n.id), index]);
      routes[edge] = points.map(({ x, y }) => ({ x: x + offset, y: y + offset }));
      // An extracted output can reuse an ID as an external port.
      if (key !== layoutKey()) delete all[layoutKey()][str([source, n.id, index])];
    }
  }
  if (!Object.keys(routes).length) return false;
  all[key] = { ...all[key], ...routes };
  return true;
}

// Run inside change(), after a wiring edit and before recording undo.
// Prune only removed edges. Never modify a loaded file simply by opening it.
function pruneWireRoutes(before) {
  const all = project.layout.wireRoutes;
  if (!all || typeof all !== "object") return;
  const graphs = doc => new Map([
    ["main", doc.graph.nodes],
    ...doc.subgraphs.map(d => [str(ref(d)), d.graph.nodes]),
  ]);
  const next = graphs(project);
  for (const [key, previous] of graphs(before)) {
    const routes = all[key];
    if (!routes || typeof routes !== "object") continue;
    const now = new Map((next.get(key) || []).map(n => [n.id, n]));
    for (const n of previous) {
      for (const [index, source] of (n.inputs || []).entries()) {
        if (!source || (now.has(source) && now.get(n.id)?.inputs?.[index] === source)) continue;
        delete routes[str([source, n.id, index])];
      }
    }
    if (!Object.keys(routes).length) delete all[key];
  }
  if (!Object.keys(all).length) delete project.layout.wireRoutes;
}

function routeButton(row, n, index) {
  const b = button(row, t("経路", "Route"), () => editWireRoute(n, index));
  b.dataset.routeIndex = index;
  b.setAttribute("aria-haspopup", "dialog");
  b.setAttribute("aria-label", t("配線経路を編集", "Edit wire route") + " #" + (index + 1));
}

function editWireRoute(n, index) {
  const source = n.inputs?.[index];
  if (composing || !source || !node(source) || node(n.id) !== n || $("wireRoute")) return;
  const key = layoutKey(), edge = str([source, n.id, index]);
  const original = wirePoints(source, n.id, index);
  // Waypoints use the saved canvas coordinates.
  if (expandedLoop) {
    expandedLoop = null;
    fit();
    draw();
  }
  const map = positions(), a = map.get(source), b = map.get(n.id);
  const start = { x: a.x + 174, y: a.y + height(node(source)) / 2 };
  const end = { x: b.x, y: b.y + pinY(n, index) };
  const dialog = el(document.body, "dialog");
  dialog.id = "wireRoute";
  dialog.setAttribute("aria-labelledby", "wireRouteTitle");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", t("配線経路を編集", "Edit wire route")).id = "wireRouteTitle";
  el(dialog, "b", source + " → " + n.id + " #" + (index + 1));
  const pointText = p => "(" + Math.round(p.x) + ", " + Math.round(p.y) + ")";
  el(dialog, "p", t("キャンバス座標で中継点を順に指定します。", "Enter waypoints in order using canvas coordinates."));
  el(dialog, "small", pointText(start) + " → " + pointText(end));
  const list = el(dialog, "ol");
  const error = el(dialog, "div");
  error.setAttribute("role", "alert");
  const actions = el(dialog, "div", undefined, "row");
  const add = button(actions, t("＋ 中継点", "+ Waypoint"), () => {
    if (composing) return;
    const last = read();
    if (!last) return;
    const from = last.at(-1) || start;
    append({ x: Math.round(from.x / 2 + end.x / 2), y: Math.round(from.y / 2 + end.y / 2) });
    refresh();
    list.lastElementChild.querySelector("input").focus();
  });
  add.id = "routeAdd";
  const reset = button(actions, t("自動経路", "Automatic"), () => {
    if (composing) return;
    list.replaceChildren();
    refresh();
    add.focus();
  });
  reset.id = "routeReset";
  el(actions, "span", undefined, "gap");
  button(actions, t("取消", "Cancel"), () => dialog.close()).id = "routeCancel";
  button(actions, t("適用", "Apply"), () => {
    if (composing) return;
    const points = read();
    if (!points) return;
    dialog.close();
    if (layoutKey() !== key || node(n.id) !== n || n.inputs?.[index] !== source ||
        str(points) === str(original)) return;
    change(() => storeWirePoints(key, edge, points));
  }, "primary").id = "routeApply";

  function refresh() {
    error.textContent = "";
    reset.disabled = !list.childElementCount;
    for (const [i, row] of Array.from(list.children).entries()) {
      for (const control of row.querySelectorAll("[data-role]")) {
        control.setAttribute("aria-label", control.dataset.role + " #" + (i + 1));
      }
      row.querySelector(".up").disabled = !row.previousElementSibling;
      row.querySelector(".down").disabled = !row.nextElementSibling;
    }
  }
  function append(point) {
    const row = el(list, "li");
    for (const axis of ["x", "y"]) {
      const label = el(row, "label", axis.toUpperCase());
      const input = el(label, "input");
      input.dataset.role = axis.toUpperCase();
      input.value = point[axis];
      input.inputMode = "decimal";
      input.oninput = () => input.removeAttribute("aria-invalid");
    }
    for (const [kind, symbol, title, move] of [
      ["up", "↑", t("上へ", "Move up"), () => row.previousElementSibling.before(row)],
      ["down", "↓", t("下へ", "Move down"), () => row.nextElementSibling.after(row)],
      ["remove", "×", t("中継点を削除", "Remove waypoint"), () => row.remove()],
    ]) {
      const control = button(row, symbol, () => {
        if (composing) return;
        move();
        refresh();
        (row.isConnected ? row.querySelector("input") : add).focus();
      }, kind);
      control.dataset.role = control.title = title;
    }
  }
  function read() {
    const points = [];
    for (const row of list.children) {
      const point = {};
      for (const input of row.querySelectorAll("input")) {
        const raw = input.value.trim(), value = Number(raw);
        if (!raw || !Number.isFinite(value)) {
          input.setAttribute("aria-invalid", "true");
          input.focus();
          error.textContent = t("有限な座標を入力してください。", "Enter finite coordinates.");
          return null;
        }
        point[input.dataset.role.toLowerCase()] = value;
      }
      points.push(point);
    }
    return points;
  }
  original.forEach(append);
  refresh();
  dialog.showModal();
}

// Automatic data paths are display geometry. Keep saved waypoints and the
// expanded-frame obstacle router independent of these short Manhattan runs.
function orthogonalPath(x, y, u, v, src, dst) {
  const points = [[x, y]];
  if (u > x) {
    if (v !== y) {
      const middle = x + (u - x) / 2;
      points.push([middle, y], [middle, v]);
    }
  } else {
    // Route backwards between vertically separated cards when possible,
    // otherwise use the nearer outer rail. Always approach both pins from
    // the correct side, even if the endpoint columns touch or coincide.
    const top = Math.min(src.top, dst.top) - 18;
    const bottom = Math.max(src.bottom, dst.bottom) + 18;
    const rail = src.bottom < dst.top ? (src.bottom + dst.top) / 2 :
      dst.bottom < src.top ? (dst.bottom + src.top) / 2 :
      y + v - 2 * top <= 2 * bottom - y - v ? top : bottom;
    const right = x + 16, left = u - 16;
    points.push([right, y], [right, rail], [left, rail], [left, v]);
  }
  points.push([u, v]);
  return points;
}

// A split requires two paths from the same output with a shared prefix.
// At each bend, compare the outgoing directions and whether a sibling
// continues straight. This is linear in path segments even for wide fan-out.
function drawJunctions(fanout, svg = $("wires"), radius = 4.5) {
  for (const [source, group] of fanout) {
    if (group.paths.length < 2) continue;
    const drawn = new Set();
    // Thousands of shared bends may precede the first split in a tall loop.
    const pending = [[group.paths, 0]];
    while (pending.length) {
      const [paths, index] = pending.pop();
      const [x, y] = paths[0][index];
      const bends = new Map();
      let reach = 0;
      for (const path of paths) {
        const [u, v] = path[index + 1];
        const distance = Math.abs(x - u) + Math.abs(y - v);
        reach = Math.max(reach, distance);
        if (index + 2 === path.length) continue;
        const [a, b] = path[index + 2];
        const direction = a === u ? (b > v ? "down" : "up") : (a > u ? "right" : "left");
        if (!bends.has(distance)) bends.set(distance, new Map());
        const branches = bends.get(distance);
        if (!branches.has(direction)) branches.set(direction, []);
        branches.get(direction).push(path);
      }
      for (const [distance, branches] of bends) {
        if (distance < reach || branches.size > 1) {
          const [u, v] = branches.values().next().value[0][index + 1];
          const key = u + "," + v;
          if (!drawn.has(key)) {
            drawn.add(key);
            const dot = document.createElementNS("http://www.w3.org/2000/svg", "circle");
            dot.classList.add("wireJunction");
            dot.dataset.source = source;
            if (group.kind) dot.dataset.wireKind = group.kind;
            dot.setAttribute("cx", u);
            dot.setAttribute("cy", v);
            dot.setAttribute("r", radius);
            dot.setAttribute("aria-hidden", "true");
            svg.append(dot);
          }
        }
        for (const branch of branches.values())
          if (branch.length > 1) pending.push([branch, index + 1]);
      }
    }
  }
}

// A nonempty reference outside the current graph is different from an
// intentionally empty input slot. Keep the ID available for repair.
function missingInputHint(source, inside = false) {
  return t("接続元が見つかりません", "Missing source") + " · " + source +
    (inside ? t("（内部を開いて確認）", " (Open inside to inspect)") :
      t("（再接続または右クリックで解除）", " (Reconnect or right-click to disconnect)"));
}
function missingInputStub(target, index, source, x, y, innerSvg) {
  const ns = "http://www.w3.org/2000/svg";
  const stub = document.createElementNS(ns, "path");
  stub.classList.add("missingSource");
  stub.dataset.target = target;
  stub.dataset.index = index;
  // The compact grid leaves nine pixels beside even a manually moved card.
  stub.setAttribute("d", "M" + (x - (innerSvg ? 9 : 30)) + " " + y + "H" + x);
  const title = document.createElementNS(ns, "title");
  title.textContent = innerSvg ? t("入力 ", "Input ") + (index + 1) + " · " + missingInputHint(source, true)
    : missingInputHint(source);
  stub.append(title);
  (innerSvg || $("wires")).append(stub);
  return title.textContent;
}

// Automatic wires from different sources sometimes share a vertical run.
// Move only overlapping runs at the same x. Keep one lane per producer so
// later junction detection sees exactly the path shown on the screen.
function separateWireLanes(runs) {
  const columns = new Map();
  for (const {edge, points} of runs) {
    if (points.length !== 4) continue;
    const [[x, y], [middle], , [u, v]] = points;
    if (!columns.has(middle)) columns.set(middle, new Map());
    const column = columns.get(middle), id = edge.dataset.source;
    if (!column.has(id)) column.set(id, {id, top:y, bottom:y, space:(u - x) / 2, paths:[]});
    const lane = column.get(id);
    lane.top = Math.min(lane.top, v);
    lane.bottom = Math.max(lane.bottom, v);
    lane.paths.push(points);
  }
  const xs = [...columns.keys()].sort((a, b) => a - b);
  for (const [i, x] of xs.entries()) {
    const lanes = [...columns.get(x).values()].sort((a,b) =>
      a.top - b.top || a.bottom - b.bottom || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
    const clearance = Math.min(i ? x - xs[i-1] : Infinity,
      i + 1 < xs.length ? xs[i+1] - x : Infinity) * .4;
    for (let first = 0; first < lanes.length;) {
      let end = first + 1, bottom = lanes[first].bottom;
      let room = Math.min(clearance, lanes[first].space * .6);
      while (end < lanes.length && lanes[end].top < bottom) {
        bottom = Math.max(bottom, lanes[end].bottom);
        room = Math.min(room, lanes[end].space * .6);
        end++;
      }
      if (end > first + 1) {
        const step = Math.min(12, 2 * room / (end - first - 1));
        for (let j = first; j < end; j++) {
          const offset = (j - (first + end - 1) / 2) * step;
          for (const path of lanes[j].paths) path[1][0] = path[2][0] = x + offset;
        }
      }
      first = end;
    }
  }
  for (const {edge, points} of runs)
    edge.setAttribute("d", points.map(([a,b], i) => (i ? "L" : "M") + a + " " + b).join(" "));
}

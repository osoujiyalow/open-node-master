// Match path() in app.js. Its y coordinate is monotone, so within the
// frame's y interval it suffices to test the exact x range of one subcurve.
function curveHitsFrame(r, x, y, u, v) {
  const d = Math.max(35, Math.abs(x - u) / 2);
  if (Math.max(y, v) < r.top || Math.min(y, v) > r.bottom ||
      Math.max(x + d, u) < r.left || Math.min(x, u - d) > r.right) return false;
  function atY(h) {
    if (h <= Math.min(y, v)) return y < v ? 0 : 1;
    if (h >= Math.max(y, v)) return y < v ? 1 : 0;
    let lo = 0, hi = 1;
    for (let i = 0; i < 40; i++) {
      const t = (lo + hi) / 2;
      if ((y + (v - y) * t * t * (3 - 2 * t) < h) === (y < v)) lo = t;
      else hi = t;
    }
    return (lo + hi) / 2;
  }
  const a = y === v ? 0 : atY(y < v ? r.top : r.bottom);
  const b = y === v ? 1 : atY(y < v ? r.bottom : r.top);
  const k = u - x - 3 * d;
  const atX = t => x + t * (3 * d + k * t * (3 - 2 * t));
  const xs = [atX(a), atX(b)];
  // x'(t) = 3 * (d + 2k*t*(1-t)). Reversed wires can turn twice.
  if (k <= -2 * d) {
    const root = Math.sqrt(1 + 2 * d / k);
    for (const t of [(1 - root) / 2, (1 + root) / 2])
      if (a < t && t < b) xs.push(atX(t));
  }
  return Math.min(...xs) <= r.right && Math.max(...xs) >= r.left;
}

function avoidExpandedFrame(edge, rect, x, y, u, v) {
  if (!curveHitsFrame(rect, x, y, u, v)) return;
  const {left, right, top, bottom, obstacles = []} = rect;
  // Keep short horizontal leads at both pins, even for reverse connections.
  const s = y >= top && y <= bottom && x < left ? Math.min(x + 16, (x + left) / 2) : x + 16;
  const t = v >= top && v <= bottom && u > right ? Math.max(u - 16, (u + right) / 2) : u - 16;
  const start = [s, y], end = [t, v];
  let best, score = Infinity;
  function candidate(...turns) {
    const points = [[x, y], start, ...turns, end, [u, v]];
    let cost = 0;
    for (let i = 1; i < points.length; ++i) {
      const [a, b] = points[i - 1], [c, d] = points[i];
      if (a === c && b === d) continue;
      const l = Math.min(a, c), r = Math.max(a, c);
      const h = Math.min(b, d), j = Math.max(b, d);
      const hits = box => r >= box.left && l <= box.right && j >= box.top && h <= box.bottom;
      if (hits(rect)) return;
      cost += r - l + j - h + 6;
      if (i === 1 || i === points.length - 1) continue;
      // Penalize backtracking across the pin even if its card isn't among
      // the bounded sample of nearby obstacles.
      if ((l <= x && x <= r && h <= y && y <= j) ||
          (l <= u && u <= r && h <= v && v <= j)) cost += 1e6;
      for (let n = 0; n < Math.min(64, obstacles.length); ++n)
        if (hits(obstacles[n])) cost += 1e5;
    }
    if (cost < score) {
      score = cost;
      best = points.filter(([a,b], i) => !i || a !== points[i-1][0] || b !== points[i-1][1]);
    }
  }
  // Two elbows and the four outer lanes suffice for one rectangular frame.
  // Try the outer lanes first to prefer clearance over grazing a corner.
  for (const h of [top - 16, bottom + 16]) candidate([s, h], [t, h]);
  // On vertical runs the two ports face opposite directions. Turn in
  // the gap between a card and the frame instead of crossing that card.
  function gap(h) {
    if (h < top) return Math.max(top - 16, (h + top) / 2);
    if (h > bottom) return Math.min(bottom + 16, (h + bottom) / 2);
    return h;
  }
  for (const l of [left - 16, right + 16]) {
    candidate([l, y], [l, v]);
    const a = l < s ? gap(y) : y;
    const b = l > t ? gap(v) : v;
    if (a !== y || b !== v)
      candidate([s, a], [l, a], [l, b], [t, b]);
  }
  candidate([s, v]);
  candidate([t, y]);
  if (!best) return; // An endpoint hidden by the frame cannot be rerouted.
  edge.setAttribute("d", "M" + best.map(p => p.join(" ")).join(" L"));
  edge.classList.add("frameDetour");
}

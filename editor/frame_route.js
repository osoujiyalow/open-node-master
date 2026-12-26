// Test the actual orthogonal segments after lane offsets. The same point
// arrays feed junction detection, so update them in place after a detour.
function bypassExpandedFrame(runs, frame) {
  const {left, right, top, bottom} = frame;
  for (const {edge, points} of runs) {
    if (edge.dataset.source === frame.id || edge.dataset.target === frame.id) continue;
    for (let i = 1; i < points.length; i++) {
      const [x,y] = points[i-1], [u,v] = points[i];
      if (Math.max(x,u) < left || Math.min(x,u) > right ||
          Math.max(y,v) < top || Math.min(y,v) > bottom) continue;
      const via = avoidExpandedFrame(edge, frame, ...points[0], ...points.at(-1));
      if (via) points.splice(0, points.length, ...via);
      break;
    }
  }
}

function avoidExpandedFrame(edge, rect, x, y, u, v) {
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
  // Two collinear legs in the same direction form one run, not a fork.
  best = best.filter(([x,y], i) => {
    if (i === 0 || i === best.length - 1) return true;
    const [a,b] = best[i-1], [c,d] = best[i+1];
    return !(x === a && x === c && (y-b)*(d-y) > 0 ||
             y === b && y === d && (x-a)*(c-x) > 0);
  });
  edge.setAttribute("d", "M" + best.map(p => p.join(" ")).join(" L"));
  edge.classList.add("frameDetour");
  return best;
}

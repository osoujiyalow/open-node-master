// UI-013. Return original indices, never invented values or lines across gaps.
function waveTrace(values) {
  const count = values.length;
  const buckets = 1024;
  const stride = Math.max(1, Math.ceil(count / buckets));
  const peaks = new Set();
  let min = Infinity, max = -Infinity;
  let runs = 0, start = -1, last = -1;
  // Identify the finite runs that own each bucket's extrema. This set stays
  // bounded even for a million alternating valid and missing samples.
  for (let base = 0; base < count; base += stride) {
    const end = Math.min(count, base + stride);
    let lo = Infinity, hi = -Infinity, lowRun, highRun;
    for (let i = base; i < end; i++) {
      const value = values[i];
      if (!Number.isFinite(value)) {
        start = -1;
        continue;
      }
      if (start < 0) {
        start = last = i;
        if (++runs === 1) peaks.add(start);
      }
      if (value < lo) { lo = value; lowRun = start; }
      if (value > hi) { hi = value; highRun = start; }
    }
    if (lowRun !== undefined) {
      peaks.add(lowRun);
      peaks.add(highRun);
      min = Math.min(min, lo);
      max = Math.max(max, hi);
    }
  }
  if (!runs) return {min:null, max:null, segments:[], limited:false};
  peaks.add(last);

  // Keep every run when possible. Otherwise keep both ends of the trace
  // and the runs containing peaks, with no segment spanning a discarded run.
  const limited = runs > 2 * buckets + 2;
  const segments = [];
  for (let i = 0; i < count;) {
    if (!Number.isFinite(values[i])) { i++; continue; }
    if (limited && !peaks.has(i)) {
      while (i < count && Number.isFinite(values[i])) i++;
      continue;
    }
    const indices = [i];
    while (i < count && Number.isFinite(values[i])) {
      let lo = i, hi = i;
      const end = Math.min(count, i + stride - i % stride);
      for (; i < end && Number.isFinite(values[i]); i++) {
        if (values[i] < values[lo]) lo = i;
        if (values[i] > values[hi]) hi = i;
      }
      const first = Math.min(lo, hi);
      if (indices.at(-1) !== first) indices.push(first);
      if (lo !== hi) indices.push(Math.max(lo, hi));
    }
    if (indices.at(-1) !== i - 1) indices.push(i - 1);
    segments.push(indices);
  }
  return {min, max, segments, limited};
}

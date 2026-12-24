// TIM-009/010. Compare only the adjacent observations, never the last valid
// interval. A reversed pair does not invalidate its following neighbour.
function regionInterval(previous, start, period) {
  if (previous == null || start < previous) return {interval:null, jitter:null};
  const interval = start - previous;
  return {interval, jitter:interval - period};
}

// Strict timing region CSV as emitted by the native CLI. Parse every integer
// directly into BigInt so timestamps above 2^53 ns never lose low bits.
function parseRegionTrace(text) {
  const header = "index,target_ns,start_ns,finish_ns,deadline_ns,overrun_ns,skipped";
  const max = 18446744073709551615n;
  // At most seven 20-digit cells, six commas and CRLF per row.
  if (typeof text !== "string" || text.length > header.length + 3 + 10000 * 148)
    throw Error(t("領域ログのサイズが不正です。", "Invalid region trace size."));
  const lines = text.replace(/^\uFEFF/, "").split(/\r?\n/, 10003);
  if (lines.at(-1) === "") lines.pop();
  if (lines[0] !== header)
    throw Error(t("領域ログの見出しが一致しません。", "Unexpected region trace header."));
  if (lines.length < 2 || lines.length > 10001)
    throw Error(t("領域ログは1～10000件で指定してください。", "Expected 1 to 10000 region samples."));

  const rows = [];
  let period, phase, previous, expected, maxJitter = null, maxOverrun = 0n, skipped = 0n;
  for (let i = 1; i < lines.length; i++) {
    const fail = (ja, en) => {
      throw Error(t("行 " + (i + 1) + " · " + ja, "Line " + (i + 1) + " · " + en));
    };
    const cells = lines[i].split(",", 8);
    if (cells.length !== 7) fail("7列が必要です。", "Expected seven columns.");
    const [index, target, start, finish, deadline, overrun, missed] = cells.map(cell => {
      if (!/^(?:0|[1-9][0-9]{0,19})$/.test(cell))
        fail("符号なし整数を指定してください。", "Expected an unsigned decimal integer.");
      const value = BigInt(cell);
      if (value > max) fail("整数が上限を超えました。", "Integer exceeds the u64 range.");
      return value;
    });
    if (index !== BigInt(i - 1)) fail("反復番号が連続していません。", "Unexpected iteration index.");
    if (i === 1) {
      period = deadline - target;
      phase = target;
      if (period < 1000n || period > 60000000000n || period % 1000n ||
          phase >= period || phase % 1000n)
        fail("周期または位相が不正です。", "Invalid period or phase.");
      expected = phase;
    }
    if (target !== expected || deadline !== target + period)
      fail("予定時刻または期限が一致しません。", "Inconsistent target or deadline.");
    if (start < target || finish < start)
      fail("開始または終了時刻が不正です。", "Invalid start or finish time.");
    if (overrun !== (finish > deadline ? finish - deadline : 0n))
      fail("超過時間が一致しません。", "Inconsistent overrun.");
    // Exactly on deadline is on time. After an overrun advance strictly
    // beyond finish, even if it coincides with a later grid boundary.
    if (missed !== (overrun === 0n ? 0n : overrun / period + 1n))
      fail("飛ばした周期数が一致しません。", "Inconsistent skipped count.");
    expected = deadline + missed * period;
    if (expected > max) fail("次の予定時刻が上限を超えました。", "Next target exceeds the u64 range.");

    const {interval, jitter} = regionInterval(previous, start, period);
    previous = start;
    if (jitter !== null) {
      const absolute = jitter < 0n ? -jitter : jitter;
      if (maxJitter === null || absolute > maxJitter) maxJitter = absolute;
    }
    if (overrun > maxOverrun) maxOverrun = overrun;
    skipped += missed;
    rows.push({index, target, start, finish, deadline, overrun, skipped:missed, interval, jitter});
  }
  return {rows, period, phase, maxJitter, maxOverrun, skipped};
}

function openRegionTrace() {
  if (composing || document.querySelector("dialog[open]") || $("traceDialog")) return;
  const dialog = el(document.body,"dialog");
  dialog.id = "traceDialog";
  dialog.setAttribute("aria-labelledby","traceTitle");
  const header = el(dialog,"div",undefined,"traceBar");
  el(header,"h2",t("周期ログ","Timing CSV")).id = "traceTitle";
  button(header,t("閉じる","Close"),() => { if (!composing) dialog.close(); });
  el(dialog,"p",t("timing region で保存した CSV を選択します。時間はすべて ns 表示です。",
    "Choose a CSV from timing region. All times are in ns."));
  const file = el(el(dialog,"label",t("実測 CSV ","Measured CSV ")),"input");
  file.id = "traceFile";
  file.type = "file";
  file.accept = ".csv";
  const error = el(dialog,"p");
  error.id = "traceError";
  error.setAttribute("role","alert");
  const body = el(dialog,"section");
  const metrics = el(body,"div",undefined,"traceMetrics");
  function metric(id, title) {
    const cell = el(metrics,"div",title);
    const value = el(cell,"strong");
    value.id = id;
    return value;
  }
  const fields = [
    metric("tracePeriod",t("周期","Period")),
    metric("tracePhase",t("位相","Phase")),
    metric("traceJitter",t("最大絶対偏差","Max |jitter|")),
    metric("traceOverrun",t("最大超過時間","Max overrun")),
    metric("traceSkipped",t("飛ばした周期数","Skipped starts"))
  ];
  el(body,"p",t("偏差は開始間隔から周期を引いた値です。棒は全体の最大絶対偏差を基準に、負は左、正は右に伸びます。",
    "Jitter is the start interval minus the period. Bars use the overall maximum magnitude. Negative extends left, positive right."));
  const nav = el(body,"div",undefined,"traceBar");
  const previous = button(nav,t("前へ","Previous"),() => show(offset - pageSize));
  const range = el(nav,"span");
  range.setAttribute("role","status");
  const next = button(nav,t("次へ","Next"),() => show(offset + pageSize));
  const scroll = el(body,"div",undefined,"traceScroll");
  scroll.tabIndex = 0;
  const table = el(scroll,"table");
  const head = el(el(table,"thead"),"tr");
  for (const name of ["#",t("予定","Target"),t("開始","Start"),t("終了","Finish"),t("期限","Deadline"),
    t("超過","Overrun"),t("飛越","Skipped"),t("間隔","Interval"),t("偏差","Jitter"),t("偏差の分布","Signed jitter")])
    el(head,"th",name).scope = "col";
  const rows = el(table,"tbody");
  rows.id = "traceRows";
  let data, offset = 0, generation = 0;
  const pageSize = 100;
  function show(start) {
    if (!data) return;
    offset = start;
    rows.replaceChildren();
    scroll.scrollTop = 0;
    const end = Math.min(start + pageSize,data.rows.length);
    range.textContent = (start + 1) + "–" + end + " / " + data.rows.length;
    previous.disabled = start === 0;
    next.disabled = end === data.rows.length;
    for (const row of data.rows.slice(start,end)) {
      const tr = el(rows,"tr");
      if (row.overrun) tr.className = "late";
      for (const key of ["index","target","start","finish","deadline","overrun","skipped","interval","jitter"])
        el(tr,"td",String(row[key] ?? "—"));
      const plot = el(el(tr,"td"),"div",undefined,"tracePlot");
      if (row.jitter && data.maxJitter) {
        const bar = el(plot,"i",undefined,row.jitter < 0n ? "early" : "delayed");
        bar.style.width = Math.abs(Number(row.jitter) / Number(data.maxJitter)) * 50 + "%";
      }
    }
  }
  function reset() {
    body.hidden = true;
    error.textContent = "";
    data = null;
    rows.replaceChildren();
    for (const field of fields) field.textContent = "";
    range.textContent = "";
  }
  reset();
  file.onchange = async () => {
    const request = ++generation, chosen = file.files[0];
    reset();
    if (!chosen) return;
    try {
      if (chosen.size > 1500000) throw Error(t("CSV が大きすぎます。","CSV too large."));
      const bytes = await chosen.arrayBuffer();
      if (!dialog.open || request !== generation) return;
      let text;
      try { text = new TextDecoder("utf-8",{fatal:true}).decode(bytes); }
      catch { throw Error(t("UTF-8 の CSV が必要です。","Expected a UTF-8 CSV.")); }
      data = parseRegionTrace(text);
      [data.period,data.phase,data.maxJitter,data.maxOverrun,data.skipped].forEach((v,i) => {
        fields[i].textContent = String(v ?? t("未計測","Not measured"));
      });
      show(0);
      body.hidden = false;
    } catch (e) {
      if (dialog.open && request === generation) { reset(); error.textContent = e.message; }
    }
  };
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  dialog.onclose = () => { generation++; dialog.remove(); };
  dialog.showModal();
}

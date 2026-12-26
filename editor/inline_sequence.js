// Preview state is local to the owner, including repeated calls to one body.
const sequenceViews = new WeakMap();
function sequenceSize() {
  return {w:650, h:270};
}
// Preview each reference in execution order, including repeated definitions.
function renderInlineSequence(card, n) {
  const seq = n.op.sequence;
  const view = el(card, "div", undefined, "inlineSequenceBody");
  view.setAttribute("role", "group");
  view.setAttribute("aria-label", t("順次実行の手順", "Sequence steps"));
  view.onpointerdown = view.ondblclick = view.onkeydown = e => e.stopPropagation();
  view.oncontextmenu = view.ondragover = view.ondrop = e => {
    e.preventDefault();
    e.stopPropagation();
  };
  view.onwheel = e => {
    if (view.classList.contains("showingStep")) {
      if (!e.ctrlKey && !e.metaKey) e.stopPropagation();
      return;
    }
    if (e.ctrlKey || e.metaKey || view.scrollWidth <= view.clientWidth) return;
    e.stopPropagation();
    if (!e.deltaX && !e.shiftKey) {
      e.preventDefault();
      view.scrollLeft += e.deltaY * (e.deltaMode === 1 ? 16 : 1);
    }
  };

  function clipped(text) {
    // Slice before building labels and tooltips; never split a surrogate pair.
    const value = String(text);
    if (value.length <= 80) return value;
    return value.slice(0, 79).replace(/[\uD800-\uDBFF]$/, "") + "…";
  }
  const summaries = new Map();
  function summary(body) {
    if (!summaries.has(body)) {
      const list = body.graph.nodes;
      const out = list.find(child => child.id === body.output);
      const raw = out?.label || "";
      const split = raw.indexOf(" / ");
      const label = split >= 0 && raw.indexOf(" / ", split + 3) < 0
        ? t(raw.slice(0, split), raw.slice(split + 3))
        : raw || body.output;
      const k = out && op(out);
      const name = items.has(k) ? title(k) : k;
      summaries.set(body, [
        t(list.length + " ノード", list.length + (list.length === 1 ? " node" : " nodes")),
        out ? t("出力 · ", "Output · ") + clipped(name) : t("出力未設定", "No output"),
        clipped(label || "—"),
      ]);
    }
    return summaries.get(body);
  }

  function stepLabel(step) {
    return step === "cleanup"
      ? t("後始末 · 元の入力", "Cleanup · Original input")
      : t("手順 ", "Step ") + (step + 1);
  }
  function addStep(r, step) {
    const body = uniqueBranchTarget(r);
    const heading = stepLabel(step);
    const target = clipped(r.id) + "@" + clipped(r.version);
    if (view.childElementCount)
      el(view, "span", step === "cleanup" ? "┊" : "→", "sequenceArrow").setAttribute("aria-hidden", "true");
    const tile = el(view, "div", undefined, "sequenceTile");
    const b = el(tile, "button", undefined, "sequenceStep");
    b.type = "button";
    b.dataset.step = String(step);
    b.disabled = !body;
    const details = body ? summary(body) : [t("参照先が見つかりません", "Missing step")];
    el(b, "span", heading, "sequenceHeading");
    el(b, "strong", target);
    details.forEach(line => el(b, "span", line));
    b.title = [heading, target, ...details].join("\n");
    b.onclick = e => {
      e.stopPropagation();
      if (composing || e.isComposing || drag || e.defaultPrevented ||
          !body || !b.isConnected || node(n.id) !== n || frameTarget(n, step) !== body) return;
      openFrame(n, step);
    };
    const preview = button(tile, t("配線を表示", "Show wiring"), e => {
      if (!ready(preview, e) || !body || frameTarget(n, step) !== body) return;
      const state = {step, left:view.scrollLeft, detail:ref(body)};
      sequenceViews.set(n, state);
      showDetail(state, body, true);
      paintInnerObservations();
    }, "sequencePreview");
    preview.dataset.step = String(step);
    preview.disabled = !body;
    preview.setAttribute("aria-label", heading + " · " + preview.textContent);
  }
  function ready(b, e) {
    return !composing && !drag && !wire && !e.defaultPrevented && b.isConnected &&
      node(n.id) === n && loopExpanded(n) && n.op.sequence === seq;
  }
  // Render only the chosen occurrence. Cleanup is its own region, not a
  // dataflow continuation from the last ordinary step.
  function showDetail(state, body, focus) {
    const {step, left} = state;
    view.replaceChildren();
    view.classList.add("showingStep");
    const pages = card.querySelector(".sequencePages");
    if (pages) pages.hidden = true;
    const detail = el(view, "div", undefined, "sequenceDetail");
    const head = el(detail, "div", undefined, "sequenceDetailBar");
    const back = button(head, t("← 手順一覧", "← All steps"), e => {
      if (!ready(back, e)) return;
      sequenceViews.set(n, {step,left});
      view.classList.remove("showingStep");
      if (pages) pages.hidden = false;
      renderPage();
      view.scrollLeft = left;
      view.querySelector('.sequencePreview[data-step="' + step + '"]')?.focus({preventScroll:true});
    }, "sequenceOverview");
    el(head, "b", stepLabel(step) + " · " + clipped(body.id) + "@" + body.version);
    const stage = el(detail, "div", undefined, "branchStage");
    drawRegionBody(stage, head, body, n, () => {
      if (n.op.sequence !== seq || uniqueBranchTarget(state.detail) !== body ||
          frameTarget(n, step) !== body) return false;
      state.scroll = [stage.scrollLeft, stage.scrollTop];
      return openFrame(n, step);
    });
    if (state.scroll) stage.scrollTo(...state.scroll);
    stage.onscroll = () => {
      if (stage.isConnected) state.scroll = [stage.scrollLeft, stage.scrollTop];
    };
    if (focus) back.focus({preventScroll:true});
  }
  const total = seq.steps.length + (seq.cleanup ? 1 : 0);
  const pageSize = 100;
  const saved = sequenceViews.get(n);
  const active = saved?.step === "cleanup" ? seq.steps.length : saved?.step;
  let offset = active >= 0 && active < total ? Math.floor(active / pageSize) * pageSize : 0;
  let previous, next, status;
  view.onscroll = () => {
    const state = sequenceViews.get(n);
    if (view.isConnected && state && !state.detail) state.left = view.scrollLeft;
  };
  function renderPage() {
    const end = Math.min(total, offset + pageSize);
    view.replaceChildren();
    summaries.clear();
    view.scrollLeft = 0;
    for (let i = offset; i < end; ++i) {
      if (i < seq.steps.length) addStep(seq.steps[i], i);
      else addStep(seq.cleanup, "cleanup");
    }
    if (!total) el(view, "span", t("手順なし", "No steps"));
    if (status) {
      status.textContent = (offset + 1) + "–" + end + " / " + total;
      previous.disabled = offset === 0;
      next.disabled = end === total;
    }
  }
  view.classList.add("sequencePaged");
  const bar = el(card, "div", undefined, "sequencePages");
  bar.onpointerdown = bar.ondblclick = bar.onkeydown = view.onpointerdown;
  bar.ondragover = bar.ondrop = bar.oncontextmenu = view.ondrop;
  if (total > pageSize) {
    function pageButton(text, cls, delta) {
      const b = el(bar, "button", text, cls);
      b.type = "button";
      b.onclick = e => {
        e.stopPropagation();
        if (composing || e.isComposing || drag || e.defaultPrevented ||
            b.disabled || !b.isConnected || node(n.id) !== n) return;
        offset += delta;
        sequenceViews.set(n, {step:offset, left:0});
        renderPage();
        if (b.disabled) (b === next ? previous : next).focus({preventScroll:true});
      };
      return b;
    }
    previous = pageButton(t("前へ", "Previous"), "sequencePrev", -pageSize);
    status = el(bar, "span");
    status.setAttribute("aria-live", "polite");
    next = pageButton(t("次へ", "Next"), "sequenceNext", pageSize);
  }
  function append(cleanup, label, hint, cls) {
    const b = button(bar, label, e => {
      e.stopPropagation();
      if (!ready(b, e) || e.isComposing || bar.hidden || job || dbg.worker) return;
      let step;
      change(() => {
        step = insertSequenceStep(current(), n, seq.steps.length, cleanup);
        sequenceViews.set(n, {step});
      });
      if (step !== undefined)
        $("nodes").querySelector('.inlineSequence .sequenceStep[data-step="' + step + '"]')
          ?.focus({preventScroll:true});
    }, cls);
    b.type = "button";
    b.title = hint;
  }
  append(false, t("＋ 手順を末尾に追加", "+ Append step"),
    t("直前の結果を受け取ります", "Receives the preceding result"), "sequenceAppend");
  if (!seq.cleanup)
    append(true, t("＋ 後始末を追加", "+ Add cleanup"),
      t("順次領域の元の入力を受け取ります", "Receives the original input"), "sequenceCleanupAdd");
  if (saved?.detail && active < total) {
    const body = uniqueBranchTarget(saved.detail);
    if (body && frameTarget(n, saved.step) === body) return showDetail(saved, body, false);
  }
  renderPage();
  if (saved) {
    const step = view.querySelector('.sequenceStep[data-step="' + saved.step + '"]');
    if (saved.left != null) view.scrollLeft = saved.left;
    else if (step) view.scrollLeft = step.offsetLeft - (view.clientWidth - step.offsetWidth) / 2;
  }
}

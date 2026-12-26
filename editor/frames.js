// Trail entries are plain values. Undo restores them alongside the cloned project.
function frameTrail() {
  return (renderFrame.trail ??= []);
}
function resetFrames() {
  renderFrame.trail = [];
}
function frameButton(parent, n) {
  if (["for_loop", "while_loop", "sequence", "case"].includes(op(n))) {
    button(parent, t("構造を開く", "Open structure") + " ↗", () =>
      openFrame(n),
    ).id = "openFrame";
  }
}
// Multiple nodes (and versions of one graph) can share a callee. Never
// infer the caller by searching other graphs for a matching node ID.
function callSite(frame) {
  const owner = frame.parent ? defs()[frame.parent - 1] : project;
  if (!owner || (frame.parent && uniqueBranchTarget(frame.caller) !== owner)) return;
  const matches = owner.graph.nodes.filter(n => n.id === frame.id);
  const n = matches[0];
  if (matches.length === 1 && op(n) === "call" && same(frame.target, n.op.call))
    return n;
}
function callNavigationReady() {
  return diagramActive() && !composing && !wire && !drag &&
    !$("caseFrame") && !document.querySelector("dialog[open]");
}
function frameViewport() {
  const canvas = $("canvas");
  return {scale, dx, dy, width:canvas.clientWidth, height:canvas.clientHeight};
}
function openCallFrame(n, target) {
  if (!callNavigationReady() || !target || !n.id?.trim() ||
      uniqueBranchTarget(n.op.call) !== target) return;
  const frame = {
    parent: scope, caller: scope ? ref(current()) : null, id: n.id,
    kind: "call", target: ref(target),
    view: frameViewport(),
  };
  if (callSite(frame) !== n) return;
  frameTrail().push(frame);
  go(defs().indexOf(target) + 1);
}
function returnToCall(frame, n) {
  if (!callNavigationReady() || frameTrail().at(-1) !== frame ||
      callSite(frame) !== n || uniqueBranchTarget(frame.target) !== current()) return;
  frameTrail().pop();
  go(frame.parent);
  restoreFrameView(frame, n);
}

// The exact preview key can differ from the wired value. Retain it even
// if several keys, including the fallback, share the same definition.
function branchSite(frame) {
  const parent = frame.parent ? defs()[frame.parent-1] : project;
  if (!parent || (frame.parent && uniqueBranchTarget(frame.caller) !== parent)) return;
  const matches = parent.graph.nodes.filter(n => n.id === frame.id);
  const n = matches[0];
  if (matches.length !== 1 || op(n) !== frame.kind) return;
  const spec = n.op[frame.kind], view = frame.branchView;
  if (!view) return branchTargets(n.op).some(r => same(frame.target, r)) ? n : undefined;
  const key = view.key;
  const r = n.op.branch ? (key ? spec.when_true : spec.when_false) :
    key === null ? spec.default : Object.hasOwn(spec.arms, key) ? spec.arms[key] : null;
  if (same(frame.target, r)) return n;
}
function openBranchFrame(n, body, child) {
  if (!callNavigationReady() || !body || node(n.id) !== n ||
      !isBranch(op(n)) || branchNavigationTarget(n) !== body) return false;
  const active = loopExpanded(n) ? displayedBranch.get(n)?.() : null;
  const frame = {
    parent:scope, caller:scope ? ref(current()) : null, id:n.id, kind:op(n),
    target:ref(body), view:frameViewport(),
    branchView:active ? {key:active.key, scroll:active.scroll, child} : null,
  };
  if (branchSite(frame) !== n) return false;
  frameTrail().push(frame);
  go(defs().indexOf(body) + 1);
  return true;
}
function returnToBranch(frame, n) {
  if (!callNavigationReady() || frameTrail().at(-1) !== frame ||
      branchSite(frame) !== n || uniqueBranchTarget(frame.target) !== current()) return;
  frameTrail().pop();
  go(frame.parent);
  const view = frame.branchView;
  if (view) {
    const source = node(n.inputs?.[0]);
    inlineBranchSelection.set(n, {
      spec:n.op[frame.kind], source, selector:source?.op.constant, key:view.key,
    });
    expandedLoop = n;
    inlineSize = {w:620, h:340};
  }
  restoreFrameView(frame, n);
  if (!view) return;
  const card = $("nodes").querySelector(".inlineBranch");
  if (card?.dataset.id !== n.id) return;
  card.querySelector(".branchStage")?.scrollTo(...view.scroll);
  const child = [...card.querySelectorAll(".branchBodyNode")].find(b => b.dataset.bodyId === view.child);
  (child || card.querySelector(".branchOpen"))?.focus({preventScroll:true});
}

function returnToExpandedStructure(frame, n) {
  if (frameTrail().at(-1) !== frame || !callNavigationReady()) return;
  const parent = frame.parent ? defs()[frame.parent - 1] : project;
  const body = current();
  const valid = (!frame.parent || uniqueBranchTarget(frame.caller) === parent) &&
    parent.graph.nodes.filter(item => item.id === frame.id).length === 1 &&
    frameOwner(frame) === n && op(n) === frame.kind &&
    uniqueBranchTarget(frame.target) === body && frameTarget(n, frame.step) === body;
  frameTrail().pop();
  go(frame.parent);
  if (!valid || node(frame.id) !== n) return;
  expandedLoop = n;
  if (frame.sequenceView) {
    inlineSize = sequenceSize();
    // A tab switch or reorder follows the active occurrence. Only reuse
    // the exact scroll offset if the original occurrence is still active.
    const {step, left} = frame.sequenceView;
    const detail = frame.sequenceView.detail && step === frame.step &&
      same(frame.sequenceView.detail, frame.target);
    sequenceViews.set(n, detail ? frame.sequenceView :
      {step:frame.step, left:step === frame.step ? left : null});
  } else inlineSize = expandedLoopSize(body);
  restoreFrameView(frame, n);
}

function restoreFrameView(frame, n) {
  selected = new Set([n.id]);
  const canvas = $("canvas"), point = viewPositions().get(n.id), view = frame.view;
  const w = canvas.clientWidth, h = canvas.clientHeight;
  scale = view.scale;
  dx = view.dx + (w - view.width) / 2;
  dy = view.dy + (h - view.height) / 2;
  // An expanded frame can be intentionally panned partly offscreen.
  // Only recenter it when a resized canvas has lost the entire frame.
  const x = dx + scale * point.x, y = dy + scale * point.y;
  const resized = w !== view.width || h !== view.height;
  const expanded = frame.scroll || frame.caseView || frame.sequenceView || frame.branchView;
  if (expanded ? resized && (x >= w || x + scale * viewWidth(n) <= 0)
                   : x < 0 || x + scale * viewWidth(n) > w)
    dx = w / 2 - scale * (point.x + viewWidth(n) / 2);
  if (expanded ? resized && (y >= h || y + scale * viewHeight(n) <= 0)
                   : y < 0 || y + scale * viewHeight(n) > h)
    dy = h / 2 - scale * (point.y + viewHeight(n) / 2);
  transform();
  draw();
  inspect();
  renderTree();
  const card = $("nodes").querySelector(".node.selected");
  if (card?.dataset.id === n.id) {
    if (frame.scroll) card.querySelector(".loopDiagram")?.scrollTo(...frame.scroll);
    if (frame.sequenceView) {
      const overview = card.querySelector(".sequenceOverview");
      if (overview) return overview.focus({preventScroll:true});
      const step = card.querySelector('.sequenceStep[data-step="' + frame.step + '"]');
      if (step && !step.disabled) {
        const view = step.closest(".inlineSequenceBody");
        if (step.offsetLeft + step.offsetWidth <= view.scrollLeft ||
            step.offsetLeft >= view.scrollLeft + view.clientWidth)
          view.scrollLeft = step.offsetLeft - (view.clientWidth - step.offsetWidth) / 2;
        return step.focus({preventScroll:true});
      }
    }
    card.tabIndex = -1;
    card.focus({preventScroll:true});
  }
}

function frameOwner(frame) {
  const owner = frame.parent ? defs()[frame.parent - 1] : project;
  return owner?.graph.nodes.find((n) => n.id === frame.id);
}
function frameTarget(n, step) {
  const config = n.op[op(n)];
  return lookup(
    op(n) === "sequence"
      ? step === "cleanup"
        ? config.cleanup
        : config.steps[step]
      : config.body,
  );
}
function openFrame(n, step = 0) {
  const kind = op(n);
  if (!["for_loop", "while_loop", "sequence", "case"].includes(kind))
    return false;
  if (composing) return true;
  const target = frameTarget(n, step);
  if (kind !== "case" && !target) {
    fail(t("参照先が見つかりません", "Missing body definition"));
    return true;
  }
  const frame = {parent:scope, id:n.id, kind, step};
  if (loopExpanded(n) && (kind === "for_loop" || kind === "while_loop")) {
    const view = $("nodes").querySelector(".inlineLoop > .loopDiagram");
    if (view && view.parentNode.dataset.id === n.id) {
      frame.caller = scope ? ref(current()) : null;
      frame.target = ref(target);
      frame.view = frameViewport();
      frame.scroll = [view.scrollLeft, view.scrollTop];
    }
  }
  if (kind === "sequence" && loopExpanded(n)) {
    const view = $("nodes").querySelector(".inlineSequence > .inlineSequenceBody");
    if (view?.parentNode.dataset.id === n.id) {
      frame.caller = scope ? ref(current()) : null;
      frame.target = ref(target);
      frame.view = frameViewport();
      const state = sequenceViews.get(n);
      frame.sequenceView = state?.detail && state.step === step
        ? clone(state) : {step, left:view.scrollLeft};
    }
  }
  if (kind === "case" && loopExpanded(n)) {
    const card = $("nodes").querySelector(".inlineCase");
    if (card?.dataset.id === n.id) {
      const offset = field => [field.scrollLeft, field.scrollTop];
      const choice = card.querySelector(".caseSelect").value;
      frame.view = frameViewport();
      frame.caseView = {
        key:choice === "default" || choice === "" ? null : Object.keys(n.op.case.arms)[Number(choice)],
        label:offset(card.querySelector(".caseKey")),
        value:offset(card.querySelector(".casePreview")),
      };
    }
  }
  frameTrail().push(frame);
  go(target ? defs().indexOf(target) + 1 : scope);
  return true;
}

function frameSelect(parent, id, caption, list, value) {
  const label = el(parent, "label", caption);
  const select = el(label, "select");
  select.id = id;
  const ids = new Set(["", ...list.map((n) => n.id)]);
  if (value) ids.add(value);
  for (const key of ids) select.add(new Option(key || "—", key));
  select.value = value || "";
  return select;
}

function usesLoopStop(owner) {
  return op(owner) === "while_loop" || owner.op.for_loop?.early_exit === true;
}

function checkStopChange(d, id) {
  if ((id || null) !== (d.stop || null) && loopBodyUses(d) > 1)
    throw Error(t("共有されている本体の停止条件は変更できません。",
      "Cannot change the stop condition of a shared body."));
}

function framePorts(parent, owner, n, kind) {
  const row = el(parent, "div", undefined, "frameRow");
  const d = current(),
    links = [],
    config = n.op[kind];
  const input = (id, caption, i) =>
    links.push(
      frameSelect(
        row,
        id,
        caption,
        owner.graph.nodes.filter((p) => p !== n),
        n.inputs?.[i],
      ),
    );
  if (kind === "for_loop") input("frameCount", t("回数", "Count"), 0);
  if (kind !== "sequence")
    input("frameInitial", t("初期値", "Initial"), links.length);
  const output = frameSelect(
    row,
    "frameOutput",
    t("出力", "Output"),
    nodes(),
    d.output,
  );
  let stop, max, early;
  if (kind === "for_loop") {
    const label = el(row, "label");
    early = el(label, "input");
    early.id = "frameEarlyExit";
    early.type = "checkbox";
    early.checked = config.early_exit === true;
    early.setAttribute("aria-controls", "frameStop");
    label.append(t("早期終了", "Early exit"));
    label.title = t("停止条件が真になった反復を完了して終了します。",
      "Finish the iteration that makes the stop condition true, then exit.");
  }
  if (early || kind === "while_loop") {
    stop = frameSelect(
      row,
      "frameStop",
      t("停止条件", "Stop"),
      nodes(),
      d.stop,
    );
  }
  if (early) {
    stop.disabled = !early.checked;
    early.onchange = () => { stop.disabled = !early.checked; };
  }
  if (kind === "while_loop") {
    max = el(el(row, "label", t("上限", "Limit")), "input");
    Object.assign(max, {
      id: "frameMax",
      type: "number",
      min: "1",
      max: "100000",
      step: "1",
      required: true,
      value: config.max_iterations,
    });
  }
  button(
    row,
    t("適用", "Apply"),
    () => {
      if (composing || current() !== d || !row.isConnected || (max && !max.reportValidity())) return;
      const stopping = stop && (!early || early.checked);
      change(() => {
        if (!output.value || (stopping && !stop.value))
          throw Error(
            t(
              "出力と停止条件を確認してください",
              "Check output and stop ports",
            ),
          );
        if (kind === "for_loop" || kind === "while_loop") {
          if (output.value !== d.output) checkLoopLink(d, "output", output.value);
          if (stopping && (early || stop.value !== d.stop)) checkLoopLink(d, "stop", stop.value);
        }
        if (links.length) {
          const inputs = (n.inputs ??= []);
          links.forEach((select, i) => (inputs[i] = select.value));
          while (inputs.length && !inputs.at(-1)) inputs.pop();
        }
        d.output = output.value;
        if (early && (early.checked || Object.hasOwn(config, "early_exit")))
          config.early_exit = early.checked;
        // Disabling early exit keeps the body's stop ID intact for other uses.
        if (stopping) d.stop = stop.value;
        if (max) config.max_iterations = max.valueAsNumber;
      });
    },
    "primary",
  ).id = "frameApply";
}

// The same edit is available in the overview and inside a step. In the
// latter case the enclosing sequence belongs to the caller, not current().
function insertSequenceStep(owner, n, index, cleanup) {
  const seq = n.op.sequence;
  const missing = () => Error(t("手順の参照先と入力配線を確認してください。",
    "Check step references and input wiring."));
  if (defs().length >= 256)
    throw Error(t("定義数の上限は256件です。", "The limit is 256 definitions."));
  const definitions = libraryIndex(defs());
  if (!seq || index < 0 || index > seq.steps.length || (cleanup && seq.cleanup) ||
      n.inputs?.length !== 1 || !n.inputs[0] ||
      owner.graph.nodes.filter(item => item.id === n.inputs[0]).length !== 1 ||
      owner.graph.nodes.filter(item => item.id === n.id).length !== 1 ||
      graphTargets(n.op).some(r => !definitions.has(libraryKey(r)))) throw missing();

  // A normal step passes the previous output through. Cleanup always
  // receives the original input, even after a change of type.
  const original = cleanup || !index;
  const source = original ? owner : definitions.get(libraryKey(seq.steps[index - 1]));
  const id = original ? n.inputs[0] : source.output;
  if (!id || source.graph.nodes.filter(item => item.id === id).length !== 1) throw missing();
  const ty = typeOf(source, id);
  if (!declaredPinType(ty))
    throw Error(t("この値の型は手順の引数にできません。",
      "This value cannot be used as a step parameter."));
  const d = {
    id: leafIdFactory(owner)(cleanup ? "cleanup" : "step"),
    version: 1,
    output: "value",
    graph: {nodes:[{id:"value", op:{param:{index:0, ty:clone(ty)}}}]},
  };
  const next = clone(seq);
  if (cleanup) next.cleanup = ref(d);
  else next.steps.splice(index, 0, ref(d));
  const candidate = clone(project);
  const parent = owner === project ? candidate : candidate.subgraphs[defs().indexOf(owner)];
  parent.graph.nodes[owner.graph.nodes.indexOf(n)].op.sequence = next;
  candidate.subgraphs.push(d);
  if (new TextEncoder().encode(str(candidate)).length >= 8 * 1024 * 1024)
    throw Error(t("保存上限の8 MiBを超えます。", "The document would exceed the 8 MiB save limit."));
  defs().push(d);
  n.op.sequence = next;
  return cleanup ? "cleanup" : index;
}

function sequenceTabs(parent, frame, owner, n) {
  const seq = n.op.sequence,
    steps = seq.steps,
    i = frame.step;
  const row = el(parent, "div", undefined, "frameRow");
  const tabs = el(row, "div", undefined, "frameTabs");
  function switchTo(index) {
    const d = frameTarget(n, index);
    if (!d) return fail(t("参照先が見つかりません", "Missing step"));
    frame.step = index;
    if (frame.sequenceView) frame.target = ref(d);
    go(defs().indexOf(d) + 1);
  }
  function tab(index, label) {
    const b = button(tabs, label, () => switchTo(index));
    b.dataset.step = index;
    if (index === i) b.setAttribute("aria-current", "step");
  }
  steps.forEach((r, j) => tab(j, j + 1 + " · " + r.id));
  if (seq.cleanup)
    tab("cleanup", t("後始末", "Cleanup") + " · " + seq.cleanup.id);
  const active = tabs.querySelector("[aria-current]");
  if (active) tabs.scrollLeft = active.offsetLeft - 4;
  function action(id, text, hint, fn, disabled = false) {
    const b = button(row, text, () => {
      if (!row.isConnected || job || dbg.worker || drag || wire ||
          frameTrail().at(-1) !== frame || n.op.sequence !== seq) return;
      change(fn);
    });
    b.id = id;
    b.title = hint;
    b.setAttribute("aria-label", hint);
    b.disabled = disabled;
  }
  function move(delta) {
    const j = i + delta;
    [steps[i], steps[j]] = [steps[j], steps[i]];
    frame.step = j;
  }
  function insert(cleanup) {
    const index = i === "cleanup" ? steps.length : i + 1;
    switchTo(insertSequenceStep(owner, n, index, cleanup));
  }
  action(
    "stepLeft",
    "←",
    t("前へ移動", "Move earlier"),
    () => move(-1),
    !(i > 0),
  );
  action(
    "stepRight",
    "→",
    t("後へ移動", "Move later"),
    () => move(1),
    !(i < steps.length - 1),
  );
  action("stepAdd", t("＋ 手順", "+ Step"), t("手順を追加", "Add step"), () =>
    insert(false),
  );
  if (!seq.cleanup)
    action(
      "cleanupAdd",
      t("＋ 後始末", "+ Cleanup"),
      t("後始末を追加", "Add cleanup"),
      () => insert(true),
    );
  action(
    "stepRemove",
    "−",
    t("定義を残して手順を外す", "Detach step, keep definition"),
    () => {
      if (i === "cleanup") delete seq.cleanup;
      else steps.splice(i, 1);
      switchTo(
        i === "cleanup" ? steps.length - 1 : Math.min(i, steps.length - 1),
      );
    },
    i !== "cleanup" && steps.length === 1,
  );
}

function restoreCaseView(frame, n, key) {
  if (!frame.caseView || scope !== frame.parent || node(frame.id) !== n ||
      !n.op.case || nodes().filter(item => item.id === n.id).length !== 1) return;
  inlineCaseSelection.set(n, {type:null, key});
  expandedLoop = n;
  inlineSize = {w:470, h:246};
  restoreFrameView(frame, n);
  const card = $("nodes").querySelector(".inlineCase");
  if (key !== null || frame.caseView.key === null) {
    card?.querySelector(".caseKey")?.scrollTo(...frame.caseView.label);
    card?.querySelector(".casePreview")?.scrollTo(...frame.caseView.value);
  }
}
function caseEditor(canvas, n, frame) {
  const box = el(canvas, "div");
  box.id = "caseFrame";
  for (const event of ["pointerdown", "wheel", "drop"])
    box.addEventListener(event, (e) => e.stopPropagation());
  const form = el(box, "div", undefined, "caseCard");
  const c = n.op.case;
  el(
    form,
    "b",
    t("一致する文字列 → 出力値（JSON）", "Exact text → Output (JSON)"),
  );
  const rows = languageCaseRows(el(form, "div"), c.arms);
  box.keyAt = rows.at;
  const controls = el(form, "div", undefined, "row");
  button(controls, t("＋ ケース", "+ Case"), () => {
    if (!composing) rows.add("", c.default).focus();
  }).id = "caseAdd";
  const fallback = field(
    "",
    str(c.default),
    false,
    el(controls, "label", t("既定値", "Default")),
  );
  fallback.id = "caseDefault";
  button(
    controls,
    t("適用", "Apply"),
    () => {
      if (composing || !box.isConnected || frameTrail().at(-1) !== frame) return;
      let key = frame.caseView?.key;
      change(() => {
        const next = rows.read(fallback);
        if (key != null) key = rows.follow(key);
        n.op.case = next;
        frameTrail().pop();
        selected = new Set([n.id]);
      });
      if (!box.isConnected && !$("caseFrame")) restoreCaseView(frame, n, key);
    },
    "primary",
  ).id = "frameApply";
}

function renderFrame() {
  const canvas = $("canvas"),
    before = canvas.clientHeight;
  $("frameBar")?.remove();
  $("caseFrame")?.remove();
  const trail = frameTrail(),
    frame = trail.at(-1);
  if (frame) {
    const kind = frame.kind, call = kind === "call", branch = isBranch(kind),
      n = call ? callSite(frame) : branch ? branchSite(frame) : frameOwner(frame);
    if (
      !n ||
      op(n) !== kind ||
      (call || branch
        ? uniqueBranchTarget(frame.target) !== current()
        : kind === "case"
        ? scope !== frame.parent
        : frameTarget(n, frame.step) !== current())
    ) {
      resetFrames();
    } else {
      const owner = frame.parent ? defs()[frame.parent - 1] : project;
      const bar = document.createElement("div");
      bar.id = "frameBar";
      if (call || branch) bar.className = "callFrame";
      canvas.before(bar);
      const head = el(bar, "div", undefined, "frameRow");
      const parentName = frame.parent
        ? owner.id + (call ? " @" + owner.version : "")
        : t("メイン", "Main");
      const back = button(
        head,
        "← " + parentName,
        () => {
          if (composing || !back.isConnected) return;
          if (call) return returnToCall(frame, n);
          if (branch) return returnToBranch(frame, n);
          if (frame.scroll || frame.sequenceView) return returnToExpandedStructure(frame, n);
          trail.pop();
          go(frame.parent);
          if (frame.caseView) restoreCaseView(frame, n, frame.caseView.key);
        },
      );
      back.id = "frameBack";
      if (call || branch) back.title = t("呼出元に戻る", "Return to caller") + " · " + parentName + " · " + n.id;
      icon(head, kind);
      el(head, "b", title(kind) + " · " + n.id);
      if (kind === "case") {
        caseEditor(canvas, n, frame);
      } else {
        el(head, "small", current().id + " @" + current().version);
        if (kind === "sequence") sequenceTabs(bar, frame, owner, n);
        if (!call && !branch) framePorts(bar, owner, n, kind);
      }
    }
  }
  if (before !== canvas.clientHeight) fit();
}

// The border is a view of the existing loop body. No synthetic graph IDs or
// duplicate parameters are written to the project.
function activeLoop() {
  const frame = frameTrail().at(-1);
  if (!frame || !["for_loop", "while_loop"].includes(frame.kind)) return;
  const owner = frameOwner(frame);
  if (owner && op(owner) === frame.kind && frameTarget(owner, 0) === current()) return owner;
}

function loopBorder(m) {
  const owner = activeLoop();
  if (!owner) return;
  let left = Infinity, right = -Infinity, top = Infinity, bottom = -Infinity;
  const include = (x, y, w, h) => {
    left = Math.min(left, x);
    top = Math.min(top, y);
    right = Math.max(right, x + w);
    bottom = Math.max(bottom, y + h);
  };
  for (const n of nodes()) {
    const p = m.get(n.id);
    include(p.x, p.y, viewWidth(n), viewHeight(n));
    if (project.layout.wireRoutes?.[layoutKey()])
      (n.inputs || []).forEach((id, i) => {
        if (m.has(id)) for (const q of wirePoints(id, n.id, i)) include(q.x, q.y, 0, 0);
      });
  }
  for (const p of annotationItems()) include(p.x, p.y, 216, 136);
  if (!Number.isFinite(left)) include(0, 0, 174, 80);
  return {owner, x:left-112, y:top-68, w:right-left+224, h:bottom-top+136};
}

function checkLoopLink(d, role, id) {
  if (role === "stop") checkStopChange(d, id);
  const ty = typeOf(d, id);
  if (role === "stop" && ty !== "bool")
    throw Error(t("停止条件には真偽値を接続してください。", "Wire a Boolean to Stop."));
  // Nested type fields may appear in a different order after JSON import.
  function equal(a, b) {
    if (a === b) return true;
    if (!a || !b || typeof a !== "object" || typeof b !== "object") return false;
    const keys = Object.keys(a);
    return keys.length === Object.keys(b).length &&
      keys.every(k => Object.hasOwn(b, k) && equal(a[k], b[k]));
  }
  if (role === "output" && !equal(ty, params(d).find(p => p.op.param.index === 0)?.op.param.ty))
    throw Error(t("前回値と同じ型を接続してください。", "Connect the same type as the previous value."));
}

function drawLoopBorder(m) {
  $("loopBorder")?.remove();
  const box = loopBorder(m);
  if (!box) return;
  const {owner, x, y, w, h} = box, d = current();
  const isFor = op(owner) === "for_loop";
  const panel = el($("world"), "div", undefined, "loopFrame " + (isFor ? "forLoop" : "whileLoop"));
  panel.id = "loopBorder";
  $("world").prepend(panel);
  panel.style.cssText = "left:"+x+"px;top:"+y+"px;width:"+w+"px;height:"+h+"px";
  el(panel, "div", (isFor ? "For" : "While") + "  ·  " + owner.id, "loopHeading");
  function terminal(role, caption, label, u, v, fn) {
    const b = button(panel, "", () => {
      if (!composing) fn();
    }, "loopTerminal");
    b.dataset.role = role;
    b.style.left = u+"px";
    b.style.top = v+"px";
    if (role !== "count") {
      const source = role === "initial" || role === "index";
      b.onclick = e => { if (!e.detail && !composing) fn(); };
      b.onpointerdown = e => {
        e.stopPropagation();
        if (source && !e.button && !composing && !e.defaultPrevented && !b.disabled) fn();
      };
      b.onpointerup = e => {
        if (!source && !e.button && !composing && !e.defaultPrevented) fn();
      };
    } else b.onpointerdown = e => e.stopPropagation();
    el(b, "b", caption);
    el(b, "small", label || "—");
    b.title = caption+" · "+(label || "—");
    return b;
  }
  if (isFor) terminal("count", t("N  回数","N  Count"), owner.inputs?.[0], 0, 30,
    () => $("frameCount")?.focus());
  function source(role, caption, i, v) {
    const p = nodes().find(n => n.op.param?.index === i);
    const b = terminal(role, caption, i ? p?.id : owner.inputs?.[isFor ? 1 : 0], 0, v, () => {
      wire = wire === p.id ? null : p.id;
      draw();
    });
    b.disabled = !p;
    if (p && wire === p.id) b.classList.add("armed");
  }
  source("initial", t("▶ 前回値","▶ Previous"), 0, h/2);
  source("index", t("i  反復番号","i  Iteration"), 1, h-30);
  function sink(role, caption, v) {
    const b = terminal(role, caption, d[role], w, v, () => {
      if (!wire) return $(role === "stop" ? "frameStop" : "frameOutput")?.focus();
      const id = wire;
      change(() => {
        checkLoopLink(d, role, id);
        d[role] = id;
      });
    });
    if (wire) b.classList.add("armed");
  }
  sink("output", t("次回値 ▶","Next ▶"), h/2);
  if (usesLoopStop(owner)) sink("stop", t("■ 停止条件","■ Stop if true"), h-30);
}

function loopBorderWires(m) {
  const box = loopBorder(m);
  if (!box) return;
  const {x,y,w,h,owner} = box;
  for (const [index, v] of [[0,h/2],[1,h-30]]) {
    const n = nodes().find(n => n.op.param?.index === index);
    if (!n) continue;
    const p = m.get(n.id);
    path(x+53,y+v,p.x,p.y+height(n)/2,"loopLink");
  }
  for (const [role,v] of [["output",h/2],["stop",h-30]]) {
    if (role === "stop" && !usesLoopStop(owner)) continue;
    const id = current()[role], p = m.get(id);
    if (p) path(p.x+viewWidth(node(id)),p.y+viewHeight(node(id))/2,x+w-53,y+v,"loopLink "+role);
  }
}

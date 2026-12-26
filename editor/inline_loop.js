function measureLoopDiagram(list) {
  const blocks = new Map(list.map(child => [child.id, { child, col: 0, pending: 0, sinks: [] }]));
  const links = [];
  for (const target of blocks.values()) {
    const dependencies = [...(target.child.inputs || []), ...(target.child.after || [])];
    dependencies.forEach((id, i) => {
      const source = id && blocks.get(id);
      if (!source) {
        // Empty slots are intentional. Order references have no input pin.
        if (id && i < (target.child.inputs?.length || 0))
          (target.missing ??= []).push({id, i, count:dependencies.length});
        return;
      }
      source.sinks.push(target);
      target.pending++;
      links.push({source, target, i, count: dependencies.length, order: i >= (target.child.inputs?.length || 0)});
    });
  }
  // Iterative layout also handles unsorted nodes and incomplete cyclic drafts.
  const ready = [...blocks.values()].filter(b => !b.pending);
  for (const b of ready) {
    for (const sink of b.sinks) {
      sink.col = Math.max(sink.col, b.col + 1);
      if (!--sink.pending) ready.push(sink);
    }
  }
  const columns = [];
  let rows = 1;
  for (const b of blocks.values()) {
    const column = columns[b.col] ??= [];
    column.push(b);
    rows = Math.max(rows, column.length);
  }

  const width = columns.length >= 4 ? 74 : 100;
  const height = rows >= 4 ? 46 : 54;
  const w = Math.max(368, columns.length * (width + 18) + 4);
  const h = Math.max(236, rows * (height + 12) + 4);
  return {columns, links, width, height, w, h};
}

// A local dependency layout, independent of the current graph's canvas and selection.
function renderLoopDiagram(card, n, body, editable, usage) {
  const view = el(card, "div", undefined, "loopDiagram");
  view.onkeydown = e => {
    if (!wire || e.key !== "Escape" || e.defaultPrevented || composing || e.isComposing || e.keyCode === 229) return;
    e.preventDefault();
    wire = null;
    draw();
  };
  // A child is not a parent selection. Never offer the parent delete action.
  view.oncontextmenu = e => {
    e.preventDefault();
    e.stopPropagation();
  };
  view.ondrop = e => {
    e.preventDefault();
    e.stopPropagation();
    const kind = e.dataTransfer.getData("application/onm");
    if (composing || drag || wire || job || dbg.worker || card.classList.contains("choosingInnerWire") ||
        !items.has(kind) || !view.isConnected || node(n.id) !== n || frameTarget(n, 0) !== body) return;
    if (!editable || !canEditInnerLoop(n, body)) {
      $("hint").textContent = t("ループの参照先を確認し、定義を開いて編集してください。",
        "Check loop references and open the definition to edit it.");
      return;
    }
    if (kind !== "constant" && !loopTargetTypes({op:kind})) {
      openFrame(n);
      if (current() === body) add(kind);
      return;
    }
    const stage = view.querySelector(".loopDiagramStage") || view;
    const rect = stage.getBoundingClientRect();
    if (!rect.width || !rect.height) return;
    const point = {
      x: (e.clientX - rect.left) * stage.offsetWidth / rect.width,
      y: (e.clientY - rect.top) * stage.offsetHeight / rect.height,
    };
    const scroll = [view.scrollLeft, view.scrollTop];
    try {
      const id = addInnerNode(n, body, kind, point);
      const next = $("nodes").querySelector(".inlineLoop > .loopDiagram");
      next?.scrollTo(...scroll);
      const added = Array.from(next?.querySelectorAll(".loopBodyNode") || [])
        .find(b => b.dataset.bodyId === id);
      added?.focus({preventScroll:true});
      added?.scrollIntoView({block:"nearest", inline:"nearest"});
    } catch (err) {
      $("hint").textContent = err.message;
    }
  };
  const list = body?.graph?.nodes;
  if (!list?.length) {
    el(view, "div", body ? t("ループ内にノードがありません", "Empty loop body")
      : t("参照先が見つかりません", "Missing body definition"), "loopDiagramEmpty");
    return;
  }
  // Keep scrolling inside a dense diagram. Leave ordinary canvas zoom available otherwise.
  view.onwheel = e => {
    if (e.ctrlKey || e.metaKey) return;
    const wide = view.scrollWidth > view.clientWidth;
    const tall = view.scrollHeight > view.clientHeight;
    if (!wide && !tall) return;
    e.stopPropagation();
    if (wide && !tall && !e.deltaX && !e.shiftKey) {
      e.preventDefault();
      view.scrollLeft += e.deltaY * (e.deltaMode === 1 ? 16 : 1);
    }
  };
  const addConstantEditor = editable ? regionConstantEditor(n, body) : () => {};
  const stage = el(view, "div", undefined, "loopDiagramStage");
  const diagram = measureLoopDiagram(list);
  innerPositions(body, diagram);
  const {columns, links, width, height, w, h} = diagram;
  stage.style.width = w + "px";
  stage.style.height = h + "px";
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("width", w);
  svg.setAttribute("height", h);
  svg.setAttribute("aria-hidden", "true");
  stage.append(svg);
  const wireType = diagramWireTypes(body);
  const addInnerPins = editable && !wire ? innerPins(stage, n, body, wireType) : () => {};
  for (const column of columns) {
    column.forEach(block => {
      const { child } = block, k = op(child);
      const b = el(stage, "button", undefined, "loopBodyNode");
      b.type = "button";
      b.dataset.bodyId = child.id;
      b.style.left = block.x + "px";
      b.style.top = block.y - height / 2 + "px";
      b.style.width = width + "px";
      b.style.height = height + "px";
      if (editable && !wire) {
        b.style.cursor = "grab";
        bindInnerMove(b, stage, n, body, child);
      }
      addConstantEditor(stage, b, child);
      if (wire) drawLoopTargets(stage, b, n, child);
      else addInnerPins(block, width, height);
      const roles = [];
      function role(cls, text) {
        b.classList.add(cls);
        roles.push(text);
      }
      if (child.op.param?.index === 0) role("loopPrevious", t("前回値", "Previous"));
      if (child.op.param?.index === 1) role("loopIteration", t("反復番号", "Iteration"));
      if (usage.elements.has(child)) role("loopElement", t("今回の要素", "Current element"));
      if (usage.arrays.has(child)) role("loopIndexed", t("[i] 配列", "[i] Array"));
      else if (child.op.param?.index >= 2) role("loopFixed", t("固定入力", "Fixed input"));
      if (child.id === body.output) role("loopNext", t("次回値", "Next"));
      if (usesLoopStop(n) && child.id === body.stop) role("loopStop", t("停止条件", "Stop"));
      const labels = child.label?.split(" / ");
      const label = labels?.length === 2 ? t(...labels) : child.label || child.id;
      const operation = items.has(k) ? title(k) : k;
      const value = child.op.constant;
      const detail = k !== "constant" ? label :
        typeof value === "string" && value.length > 100
          ? brief(value.slice(0, 99).replace(/[\uD800-\uDBFF]$/, "") + "…") : brief(value);
      const caption = roles.join(" · ") || operation;
      el(b, "b", caption);
      el(b, "small", roles.length && k !== "param" ? operation + " · " + detail : detail);
      b.title = [caption, operation, label, child.id, detail].filter((v, i, all) => all.indexOf(v) === i).join(" · ");
      b.setAttribute("aria-label", t("ループ内で開く · ", "Open in loop · ") + b.title);
      drawMissingRegionInputs(svg, block, b, height);
      if (editable) bindInnerKeyboard(b, n, body, child);
      if (editable) bindInnerActions(b, n, body, child);
      bindInnerDebug(b, n, body, child, editable);
      bindInnerMenu(b, n, body, child);
      b.onpointerdown = b.ondblclick = e => e.stopPropagation();
      b.onclick = e => {
        e.stopPropagation();
        if (wire || composing || e.defaultPrevented || !b.isConnected || frameTarget(n, 0) !== body) return;
        openFrame(n);
        if (current() !== body) return;
        selected = new Set([child.id]);
        draw();
        inspect();
      };
    });
  }
  const manual = project.layout.loopPositions?.[libraryKey(body)];
  drawDiagramLinks(svg, links, width, height, h, manual ? columns.flat() : null, wireType, body);
}

// Manual positions can invalidate logical column adjacency. Check the final
// paths after lane separation. The automatic grid needs no collision scan.
function clearInnerCards(runs, blocks, width, height, h) {
  const boxes = blocks.map(b => ({
    left: b.x, right: b.x + width, top: b.y - height / 2, bottom: b.y + height / 2
  }));
  // Bound work on imported layouts with unusually large numbers of edges.
  let budget = 2000000;
  for (const {edge, points} of runs) {
    if ((budget -= boxes.length * (points.length + 1)) < 0) break;
    const blocked = boxes.some(({left, right, top, bottom}) => {
      for (let i = 1; i < points.length; i++) {
        const [x,y] = points[i-1], [u,v] = points[i];
        if (Math.min(x,u) < right && Math.max(x,u) > left &&
            Math.min(y,v) < bottom && Math.max(y,v) > top) return true;
      }
      return false;
    });
    if (!blocked) continue;
    const [x,y] = points[0], [u,v] = points.at(-1);
    const via = y + v < h ? 2 : h - 2;
    // innerPositions leaves at least ten pixels between cards. Each
    // vertical run can step around a card with three pixels to spare.
    function shoulder(a, b) {
      const sign = Math.sign(via - b);
      const path = [[a,b]];
      const hits = boxes.filter(r => r.left < a && a < r.right &&
        r.top < Math.max(b,via) && r.bottom > Math.min(b,via));
      hits.sort((p,q) => sign * (p.top - q.top));
      for (const r of hits) {
        const side = a - r.left < r.right - a ? r.left - 3 : r.right + 3;
        const enter = sign > 0 ? r.top - 3 : r.bottom + 3;
        // Even a card at the four-pixel margin must leave a distinct
        // segment between the last bend and the outer rail.
        const exit = sign > 0 ? Math.min(r.bottom + 3, via - 1) : Math.max(r.top - 3, via + 1);
        path.push([a,enter], [side,enter], [side,exit], [a,exit]);
      }
      path.push([a,via]);
      return path;
    }
    const lead = u > x ? Math.min(4, (u - x) / 3) : 4;
    points.length = 1;
    for (const point of shoulder(x + lead, y)) points.push(point);
    for (const point of shoulder(u - lead, v).reverse()) points.push(point);
    points.push([u,v]);
    edge.setAttribute("d", points.map(([a,b], i) => !i ? "M" + a + " " + b :
      b === points[i-1][1] ? "H" + a : "V" + b).join(" "));
  }
}

function regionInputY(target, i, count, height) {
  return target.y + (i + 1) * (height - 10) / (count + 1) - (height - 10) / 2;
}

function drawMissingRegionInputs(svg, block, button, height) {
  if (!block.missing) return;
  const hints = block.missing.map(({id, i, count}) =>
    missingInputStub(block.child.id, i, id, block.x, regionInputY(block, i, count, height), svg));
  // The SVG is aria-hidden, so expose the same information on the node.
  const text = "\n" + hints.join("\n");
  button.title += text;
  button.setAttribute("aria-label", button.getAttribute("aria-label") + text);
}

function drawDiagramLinks(svg, links, width, height, h, blocks, wireType, body) {
  const ns = svg.namespaceURI;
  const runs = [], fanout = new Map();
  for (const {source, target, i, count, order} of links) {
    const x = source.x + width, y = source.y, u = target.x;
    const v = regionInputY(target, i, count, height);
    const edge = document.createElementNS(ns, "path");
    edge.dataset.source = source.child.id;
    edge.dataset.target = target.child.id;
    if (order) edge.classList.add("order");
    else edge.dataset.index = i;
    const adjacent = target.col === source.col + 1 && u > x;
    if (!order) {
      if (wireType) {
        const info = wireType(edge, source.child.id);
        const label = document.createElementNS(ns, "title");
        label.textContent = source.child.id + " · " + info.label + " → " + target.child.id +
          t(" · 入力 ", " · Input ") + (i + 1);
        edge.append(label);
      }
      let points;
      if (adjacent) {
        // Forward connections use the same lane spacing as the parent.
        points = orthogonalPath(x, y, u, v);
      } else {
        // The compact grid has only nine pixels at its outer margins.
        const via = y + v < h ? 3 : h - 3;
        const lead = u > x ? Math.min(7, (u - x) / 3) : 7;
        const a = x + lead, b = u - lead;
        points = [[x,y], [a,y], [a,via], [b,via], [b,v], [u,v]];
        edge.setAttribute("d", "M" + x + " " + y + " H" + a + " V" + via +
          " H" + b + " V" + v + " H" + u);
      }
      runs.push({edge, points});
      if (!fanout.has(source.child.id)) fanout.set(source.child.id, {kind:edge.dataset.wireKind, paths:[]});
      fanout.get(source.child.id).paths.push(points);
    } else if (adjacent) {
      const mid = (x + u) / 2;
      edge.setAttribute("d", "M" + x + " " + y + " C" + mid + " " + y + " " + mid + " " + v + " " + u + " " + v);
    } else {
      // Long links use the outer gutter to avoid covering intermediate cards.
      const via = y + v < h ? 3 : h - 3;
      edge.setAttribute("d", "M" + x + " " + y + " Q" + (x + 7) + " " + y + " " + (x + 7) + " " + via +
        " H" + (u - 7) + " Q" + (u - 7) + " " + v + " " + u + " " + v);
    }
    if (!order && body) paintWireIssue(edge, target.child, i, body);
    // Layout combines both lists. Diagnostics number each list independently.
    const slot = order ? i - (target.child.inputs?.length || 0) : i;
    markCycleWire(edge, body, target.child, source.child.id, slot, order ? "after" : "input");
    svg.append(edge);
  }
  separateWireLanes(runs.filter(r => r.points.length <= 4));
  if (blocks) clearInnerCards(runs, blocks, width, height, h);
  drawJunctions(fanout, svg, 3);
}

// Keep the pending connection local to this diagram. Redrawing or changing
// scope discards it without touching the parent's wire or the saved graph.
function innerPins(stage, loop, body, wireType) {
  // Keep selection and Escape scoped to a single preview, even when the
  // surrounding card survives a change of branch or sequence step.
  const isLoop = !!(loop.op.for_loop || loop.op.while_loop);
  const card = isLoop ? stage.closest(".inlineLoop") : stage;
  const inputs = [], terminals = [], plans = new Map();
  let source, active;
  let dismissHint;
  function registerTarget(socket, plan) {
    plans.set(socket, plan);
    function show(e) {
      if (!active || !ready(e) || !socket.isConnected || socket.disabled ||
          document.querySelector(".innerDragPreview")) return;
      if (socket.hasAttribute("aria-describedby")) return;
      dismissHint?.();
      const hint = el(document.body, "div", undefined, "innerConnectionHint");
      hint.id = "innerConnectionHint";
      hint.setAttribute("role", "tooltip");
      showInnerPlan(socket, plans, hint, t("選択して接続", "Select to connect"));
      socket.setAttribute("aria-describedby", hint.id);
      const events = new AbortController();
      const options = {signal:events.signal};
      const redraw = new MutationObserver(() => {
        if (!socket.isConnected || !stage.isConnected) hide();
      });
      redraw.observe($("nodes"), {childList:true, subtree:true});
      function hide() {
        events.abort();
        redraw.disconnect();
        socket.removeAttribute("aria-describedby");
        hint.remove();
        dismissHint = null;
      }
      dismissHint = hide;
      socket.addEventListener("blur", hide, options);
      socket.addEventListener("pointerleave", () => {
        if (document.activeElement !== socket) hide();
      }, options);
      window.addEventListener("blur", hide, options);
      window.addEventListener("resize", hide, options);
      window.addEventListener("scroll", () => {
        // Tabbing to a socket may scroll its frame after focus has fired.
        if (document.activeElement !== socket || !socket.isConnected) return hide();
        positionInnerHint(socket, hint);
      }, {...options, capture:true});
      window.addEventListener("compositionstart", hide, options);
      window.addEventListener("keydown", event => {
        if (event.key === "Escape") hide();
      }, {...options, capture:true});
    }
    socket.onfocus = socket.onpointerenter = show;
  }
  function terminal(role, label, hint) {
    const target = el(card, "button", label, "innerTerminal");
    target.remove();
    target.type = "button";
    target.dataset.role = role;
    target.onpointerdown = target.ondblclick = e => e.stopPropagation();
    target.oncontextmenu = e => { e.preventDefault(); e.stopPropagation(); };
    target.onclick = e => {
      e.stopPropagation();
      if (!ready(e) || !source || !target.isConnected || document.querySelector(".innerDragPreview")) return;
      try {
        if (!connectInnerTerminal(loop, body, source, role)) {
          active.focus({preventScroll:true});
          choose(null, null);
        }
      } catch (error) {
        fail(error.message);
      }
    };
    registerTarget(target, () => planInnerTerminal(loop, body, source, role));
    terminals.push({target, hint});
  }
  if (isLoop) terminal("output", t("次回値", "Next"), t("次回値に指定", "Use as next value"));
  if (isLoop && usesLoopStop(loop))
    terminal("stop", t("停止条件", "Stop"), t("停止条件に指定", "Use as stop condition"));
  // Use the existing collection button's space only for an eligible output.
  // The ordinary dialog remains available for other types and shared loops.
  const fallback = isLoop && card.querySelector(".loopCollectButton");
  function collectable() {
    if (!source || job || dbg.worker || scope || !loop.op.for_loop || op(source) === "param" ||
        node(loop.id) !== loop || lookup(loop.op.for_loop.body) !== body) return false;
    try {
      const byId = checkInnerEndpoints(loop, body, source, source);
      return innerWireSourceType(body, byId, source, null) === "number" &&
        collectionChoices(loop).values.includes(source.id);
    } catch { return false; }
  }
  let collect;
  if (fallback) {
    collect = document.createElement("button");
    collect.type = "button";
    collect.className = "innerTerminal";
    collect.dataset.role = "collect";
    collect.textContent = t("収集", "Collect");
    collect.setAttribute("aria-haspopup", "dialog");
    collect.onpointerdown = collect.ondblclick = e => e.stopPropagation();
    collect.oncontextmenu = e => { e.preventDefault(); e.stopPropagation(); };
    registerTarget(collect, () => {
      if (!collectable()) throw Error(t("数値の出力を選び直してください。", "Select a numeric output again."));
      return true;
    });
    collect.onclick = e => {
      e.stopPropagation();
      if (!ready(e) || !collect.isConnected || !fallback.isConnected ||
          document.querySelector(".innerDragPreview,dialog[open]") || !collectable()) return;
      const chosen = source;
      active.focus({preventScroll:true});
      choose(null, null);
      openCollection(loop, chosen);
    };
  }
  function choose(pin, child) {
    dismissHint?.();
    if (active) active.setAttribute("aria-pressed", "false");
    active = pin;
    source = child;
    if (active) active.setAttribute("aria-pressed", "true");
    card.classList.toggle("choosingInnerWire", !!active);
    for (const {target, hint} of terminals) {
      if (!active) target.remove();
      else {
        target.title = hint + " · " + source.id;
        target.setAttribute("aria-label", target.title);
        card.append(target);
      }
    }
    if (collect) {
      fallback.hidden = collectable();
      if (fallback.hidden) {
        collect.title = t("収集する値に指定", "Choose as the value to collect") + " · " + source.id;
        collect.setAttribute("aria-label", collect.title);
        card.append(collect);
      } else collect.remove();
    }
    for (const input of inputs) {
      if (active) stage.append(input);
      else input.remove();
    }
  }
  function ready(e) {
    return !composing && !drag && !wire && !e.defaultPrevented &&
      stage.isConnected && (isLoop ? loopExpanded(loop) :
        !job && !dbg.worker && displayedRegionBody(loop) === body);
  }
  // A captured pointer can generate a click on the source even after a drop.
  // Consume that click only, never a keyboard activation or the next press.
  function suppressClick(id) {
    const guard = new AbortController();
    const options = {capture:true, signal:guard.signal};
    window.addEventListener("pointerdown", () => guard.abort(), options);
    window.addEventListener("click", e => {
      if (!e.detail || (e.pointerId !== undefined && e.pointerId !== id)) return;
      guard.abort();
      e.preventDefault();
      e.stopImmediatePropagation();
    }, options);
  }
  function startDrag(down, output, child) {
    down.stopPropagation();
    if (!down.isPrimary || down.button !== 0 || !ready(down)) return;
    const id = down.pointerId;
    const events = new AbortController();
    const options = {capture:true, signal:events.signal};
    let preview, hovered;
    function targetAt(e) {
      const hit = document.elementFromPoint(e.clientX, e.clientY);
      if (!hit || hit.disabled || !card.contains(hit)) return null;
      return plans.has(hit) ? hit : null;
    }
    function finish(target) {
      events.abort();
      preview?.remove();
      if (output.hasPointerCapture(id)) output.releasePointerCapture(id);
      suppressClick(id);
      if (target && active === output) target.click();
      if (active) choose(null, null);
    }
    function cancel() { finish(null); }
    window.addEventListener("pointermove", e => {
      if (e.pointerId !== id) return;
      if (e.buttons !== 1 || !ready(e) || !output.isConnected) return cancel();
      if (!preview) {
        if (Math.hypot(e.clientX - down.clientX, e.clientY - down.clientY) < 4) return;
        try { output.setPointerCapture(id); } catch { return cancel(); }
        choose(output, child);
        preview = innerDragPreview(output, plans);
      }
      hovered = targetAt(e);
      preview.move(e.clientX, e.clientY, hovered);
    }, options);
    window.addEventListener("pointerup", e => {
      if (e.pointerId !== id) return;
      if (e.button !== 0 || !ready(e) || !output.isConnected) return cancel();
      if (!preview) return events.abort(); // Ordinary click.
      // Never commit to a different socket after a layout change.
      finish(hovered === targetAt(e) ? hovered : null);
    }, options);
    for (const type of ["pointercancel", "lostpointercapture"]) {
      window.addEventListener(type, e => {
        if (e.pointerId === id) cancel();
      }, options);
    }
    window.addEventListener("keydown", e => {
      if (e.key !== "Escape") return;
      if (!e.isComposing && !composing) e.preventDefault();
      cancel();
    }, options);
    window.addEventListener("scroll", () => { if (preview) cancel(); }, options);
    window.addEventListener("resize", cancel, options);
    window.addEventListener("compositionstart", cancel, options);
    window.addEventListener("blur", cancel, {signal:events.signal});
  }
  function pin(cls, text, id, x, y, help) {
    const p = el(stage, "button", text, cls);
    p.type = "button";
    p.dataset.bodyId = id;
    p.style.left = x + "px";
    p.style.top = y + "px";
    p.title = id + " · " + help;
    p.setAttribute("aria-label", p.title);
    p.onpointerdown = p.ondblclick = e => e.stopPropagation();
    return p;
  }
  card.addEventListener("keydown", e => {
    if (e.key !== "Escape" || !active || e.isComposing || e.keyCode === 229 || !ready(e)) return;
    e.preventDefault();
    active.focus({preventScroll:true});
    choose(null, null);
  });
  return ({child, x, y}, width, height) => {
    const types = loopTargetTypes(child);
    if (!types && !["constant", "param"].includes(op(child))) return;
    if (!types) {
      try {
        if (!["number", "bool", "text", "array"].includes(typeOf(body, child.id))) return;
      } catch { return; }
    }
    const output = pin("innerOutput", "", child.id, x + width - 8, y - 7,
      t("枠内の出力を選択またはドラッグ", "Select or drag output inside region"));
    const info = wireType(output, child.id);
    output.title += " · " + info.label;
    output.setAttribute("aria-label", output.title);
    output.setAttribute("aria-pressed", "false");
    output.onpointerdown = e => startDrag(e, output, child);
    output.onclick = e => {
      e.stopPropagation();
      if (!ready(e) || document.querySelector(".innerDragPreview")) return;
      if (active === output) choose(null, null);
      else choose(output, child);
    };
    if (!types) return;
    for (const [index, type] of types.entries()) {
      if (index < (child.inputs?.length ?? 0) && child.inputs[index] !== "") continue;
      const input = pin("innerInput", String(index + 1), child.id, x - 10,
        y - height / 2 + height * (index + 0.5) / types.length - 9,
        t("枠内で接続", "Connect inside region") + " #" + (index + 1) + " · " + type);
      input.dataset.index = index;
      input.remove();
      registerTarget(input, () => planInnerWire(loop, body, source, child, index));
      inputs.push(input);
      input.onclick = e => {
        e.stopPropagation();
        if (!ready(e) || !source || document.querySelector(".innerDragPreview")) return;
        try {
          connectInnerWire(loop, body, source, child, index);
        } catch (error) {
          fail(error.message);
        }
      };
    }
  };
}

function drawInnerAdd(header, toggle, loop, body) {
  const control = el(header, "button", t("＋ 枠内に追加", "+ Add inside"), "loopAddNode");
  header.insertBefore(control, toggle);
  control.type = "button";
  control.disabled = !!wire;
  control.setAttribute("aria-haspopup", "dialog");
  control.onpointerdown = control.ondblclick = e => e.stopPropagation();
  control.oncontextmenu = e => { e.preventDefault(); e.stopPropagation(); };
  control.onclick = e => {
    e.stopPropagation();
    if (composing || wire || drag || e.defaultPrevented || !control.isConnected ||
        !canEditRegionBody(loop, body) || document.querySelector("dialog[open]")) return;
    const dialog = el(document.body, "dialog");
    dialog.id = "innerAddDialog";
    dialog.setAttribute("aria-labelledby", "innerAddTitle");
    dialog.onclose = () => dialog.remove();
    dialog.oncancel = e => { if (composing) e.preventDefault(); };
    el(dialog, "h2", t("枠内にノードを追加", "Add a node inside the region")).id = "innerAddTitle";
    el(dialog, "p", loop.id + " › " + body.id + " @" + body.version);
    const label = el(dialog, "label", t("ノードの種類", "Node type"));
    const kind = el(dialog, "select");
    label.htmlFor = kind.id = "innerAddKind";
    for (const op of items.keys())
      if (op === "constant" || loopTargetTypes({op}))
        kind.add(new Option(title(op) + " · " + op, op));
    kind.add(new Option(t("真偽値定数", "Boolean constant") + " · bool", "bool_constant"));
    kind.add(new Option(t("文字列定数", "Text constant") + " · text", "text_constant"));
    kind.add(new Option(t("数値配列定数", "Numeric array constant") + " · f64[]", "array_constant"));
    kind.value = "constant";
    const error = el(dialog, "div");
    error.setAttribute("role", "alert");
    const row = el(dialog, "div", undefined, "loopConstantActions");
    button(row, t("取消", "Cancel"), () => {
      if (!composing) dialog.close();
    }).id = "innerAddCancel";
    button(row, t("追加", "Add"), () => {
      if (composing || !dialog.open || !control.isConnected) return;
      try {
        const id = addInnerNode(loop, body, kind.value);
        dialog.close();
        const added = Array.from($("nodes").querySelectorAll(".loopBodyNode,.branchBodyNode"))
          .find(b => b.dataset.bodyId === id);
        added?.focus({preventScroll:true});
        added?.scrollIntoView({block:"nearest", inline:"nearest"});
      } catch (e) {
        error.textContent = e.message;
      }
    }, "primary").id = "innerAddApply";
    dialog.showModal();
    kind.focus();
  };
}

function bindInnerActions(b, owner, body, child) {
  if (!loopTargetTypes(child) && op(child) !== "constant") return;
  b.setAttribute("aria-keyshortcuts", [b.getAttribute("aria-keyshortcuts"), "Shift+F10"].filter(Boolean).join(" "));
  if (child.inputs?.some(Boolean))
    b.title += t(" · 右クリックで入力配線を解除", " · Right-click to disconnect input");
  b.oncontextmenu = e => {
    if (child.inputs?.some(Boolean)) openInnerWireDialog(e, b, owner, body, child);
    else openInnerRemoveDialog(e, b, owner, body, child);
  };
  b.onkeydown = e => {
    if (e.key === "ContextMenu" || (e.shiftKey && e.key === "F10")) b.oncontextmenu(e);
  };
}

function openInnerRemoveDialog(event, block, loop, body, child) {
  event.preventDefault();
  event.stopPropagation();
  if (event.isComposing || event.keyCode === 229 || composing || drag || wire ||
      !block.isConnected || document.querySelector("dialog[open]") ||
      !canRemoveInnerNode(loop, body, child)) return;
  const dialog = el(document.body, "dialog");
  dialog.id = "innerRemoveDialog";
  dialog.setAttribute("aria-labelledby", "innerRemoveTitle");
  dialog.setAttribute("aria-describedby", "innerRemoveName");
  dialog.onclose = () => dialog.remove();
  dialog.oncancel = e => { if (composing) e.preventDefault(); };
  el(dialog, "h2", t("このノードを削除しますか？", "Remove this node?")).id = "innerRemoveTitle";
  el(dialog, "p", loop.id + " › " + child.id + " · " + block.title).id = "innerRemoveName";
  const error = el(dialog, "div");
  error.setAttribute("role", "alert");
  const actions = el(dialog, "div", undefined, "loopConstantActions");
  const cancel = button(actions, t("取消", "Cancel"), () => {
    if (!composing) dialog.close();
  });
  cancel.id = "innerRemoveCancel";
  button(actions, t("削除", "Remove"), () => {
    if (!dialog.open || composing || !block.isConnected) return;
    try {
      removeInnerNode(loop, body, child);
      dialog.close();
      $("nodes").querySelector(".loopAddNode")?.focus({preventScroll:true});
    } catch (e) {
      error.textContent = e.message;
    }
  }).id = "innerRemoveApply";
  dialog.showModal();
  cancel.focus();
}

// Hover, keyboard focus and drag share validation and viewport placement.
function showInnerPlan(socket, plans, hint, action) {
  let status;
  try {
    if (plans.get(socket)() === null) {
      status = "unchanged";
      hint.textContent = t("すでに接続されています", "Already connected");
    } else {
      status = "valid";
      hint.textContent = action;
    }
  } catch (error) {
    status = "invalid";
    hint.textContent = error.message;
  }
  hint.dataset.status = status;
  positionInnerHint(socket, hint);
}

function positionInnerHint(socket, hint) {
  const box = socket.getBoundingClientRect();
  // Keep adjacent Stop and Next buttons visible when there is room beside them.
  if (socket.classList.contains("innerTerminal") && box.right + 18 + hint.offsetWidth <= innerWidth) {
    hint.style.left = box.right + 10 + "px";
    hint.style.top = Math.max(8, Math.min(box.top, innerHeight - hint.offsetHeight - 8)) + "px";
    return;
  }
  // The target name sits immediately to the right of an input socket.
  const before = box.left - hint.offsetWidth - 10;
  const left = socket.classList.contains("innerInput") && before >= 8
    ? before : Math.min(box.left, innerWidth - hint.offsetWidth - 8);
  const top = box.top - hint.offsetHeight - 10;
  hint.style.left = Math.max(8, left) + "px";
  hint.style.top = (top >= 8 ? top : box.bottom + 10) + "px";
}

// The cursor and the socket rects are in viewport coordinates. Keep the
// temporary path out of the scaled, scrollable diagram and its hit tests.
function innerDragPreview(output, plans) {
  const ns = "http://www.w3.org/2000/svg";
  const overlay = document.createElementNS(ns, "svg");
  overlay.classList.add("innerDragPreview");
  overlay.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(ns, "path");
  overlay.append(path);
  document.body.append(overlay);
  const hint = el(document.body, "div", undefined, "innerDragHint");
  hint.setAttribute("role", "status");
  hint.hidden = true;
  overlay.dataset.status = "free";
  let socket;
  function highlight(next) {
    if (socket) {
      socket.classList.remove("innerDropTarget");
      delete socket.dataset.dropStatus;
    }
    socket = next;
    hint.hidden = !socket;
    if (!socket) {
      overlay.dataset.status = "free";
      hint.textContent = "";
      return;
    }
    // Check only when the socket changes. Release still runs all checks again.
    showInnerPlan(socket, plans, hint, t("離して接続", "Release to connect"));
    socket.classList.add("innerDropTarget");
    socket.dataset.dropStatus = overlay.dataset.status = hint.dataset.status;
  }
  return {
    move(x, y, target) {
      if (target !== socket) highlight(target);
      const from = output.getBoundingClientRect();
      const sx = from.left + from.width / 2, sy = from.top + from.height / 2;
      if (socket) {
        const to = socket.getBoundingClientRect();
        x = to.left;
        y = to.top + to.height / 2;
      }
      const bend = Math.max(22, Math.min(120, Math.abs(x - sx) / 2));
      path.setAttribute("d", "M " + sx + " " + sy + " C " + (sx + bend) + " " + sy +
        " " + (x - bend) + " " + y + " " + x + " " + y);
      path.classList.toggle("snapped", !!socket);
    },
    remove() {
      highlight(null);
      hint.remove();
      overlay.remove();
    },
  };
}

// The menu shares the editor's selection, undo stack and wiring operations.
(() => {
  const menu = $("menu"),
    canvas = $("canvas"),
    modifier = /Mac|iPad|iPhone/.test(navigator.platform) ? "⌘" : "Ctrl+";

  function close() {
    menu.hidden = true;
    menu.replaceChildren();
  }

  function action(id, label, run, shortcut) {
    const owner = current();
    const b = button(menu, "", () => {
      if (!b.isConnected || menu.hidden) return;
      close();
      if (
        composing ||
        current() !== owner ||
        $("caseFrame") ||
        !diagramActive()
      )
        return;
      run();
    });
    b.dataset.action = id;
    b.setAttribute("role", "menuitem");
    el(b, "span", label);
    if (shortcut) el(b, "kbd", shortcut);
    return b;
  }

  function divider() {
    el(menu, "hr");
  }

  function select(ids) {
    selected = new Set(ids);
    wire = null;
    draw();
    inspect();
  }

  function selectAll() {
    select(nodes().map((n) => n.id));
  }

  function rename() {
    const input = $("panel").querySelector("input");
    input?.focus();
    input?.select();
  }

  function duplicate() {
    const originals = nodes().filter((n) => selected.has(n.id));
    if (!originals.length) return;
    change(() => {
      const m = positions(),
        copies = clone(originals),
        mapping = new Map(),
        used = new Set(nodes().map((n) => n.id));
      let nextParam = params(current()).length;
      // Reserve all IDs before rewriting any edge, including forward references.
      for (const n of copies) {
        const base = n.id + "_copy";
        let id = base;
        for (let i = 2; used.has(id); i++) id = base + i;
        mapping.set(n.id, id);
        used.add(id);
      }
      // Keep the group together, even when copying the same originals twice.
      const occupied = new Set([...m.values()].map(({ x, y }) => x + "," + y));
      let offset = 36;
      while (
        offset <= 36 * occupied.size &&
        originals.some(({ id }) => {
          const { x, y } = m.get(id);
          return occupied.has(x + offset + "," + (y + offset));
        })
      )
        offset += 36;
      for (const n of copies) {
        const p = m.get(n.id);
        n.id = mapping.get(n.id);
        // Keep gaps before connected ports editable, just as connect() does.
        // Order edges have no positional meaning, so drop external ones entirely.
        if (n.inputs) {
          n.inputs = n.inputs.map((id) => mapping.get(id) ?? "");
          while (n.inputs.length && !n.inputs.at(-1)) n.inputs.pop();
        }
        if (n.after)
          n.after = n.after.filter((id) => mapping.has(id)).map((id) => mapping.get(id));
        // Call targets and port IDs belong to the referenced definition.
        if (op(n) === "param") n.op.param.index = nextParam++;
        m.set(n.id, { x: p.x + offset, y: p.y + offset });
        nodes().push(n);
      }
      copyWireRoutes(originals, layoutKey(), mapping, offset);
      storePositions(m);
      selected = new Set(mapping.values());
    });
  }

  function debugAction(kind, target, source = null) {
    const region = source?.region;
    const graph = region ? ref(region.body) : debugGraph(),
      isBreak = kind === "breakpoint",
      marks = isBreak ? dbg.breaks : dbg.probes,
      key = debugKey(graph, target.id),
      active = marks.has(key);
    const label = isBreak
      ? active
        ? t("ブレークポイントを解除", "Remove breakpoint")
        : t("ブレークポイントを設定", "Set breakpoint")
      : active
        ? t("プローブを解除", "Remove probe")
        : t("プローブを追加", "Add probe");
    const suffix = source || selected.size > 1 ? " · " + target.id : "";
    const b = action(
      kind,
      label + suffix,
      () => {
        if (region) {
          // Preview selection can change in place without changing the parent.
          const {caller, body, stage} = region;
          if (!stage.isConnected || wire || drag || job || dbg.state === "running" ||
              !innerDebugTarget(caller, body, graph, target, source.sourceId) ||
              !innerDebugTarget(caller, body, graph, source.owner, source.targetId)) return;
        } else if (node(target.id) !== target || debugKey(debugGraph(), target.id) !== key ||
                   (source && node(source.owner.id) !== source.owner)) return;
        if (source && source.owner.inputs?.[source.index] !== target.id) return;
        if ((isBreak ? dbg.breaks : dbg.probes).has(key) !== active) return;
        debugToggle(kind, graph, target.id);
      },
      isBreak ? "F9" : undefined,
    );
    b.title = label + " · " + target.id;
    b.setAttribute("role", "menuitemcheckbox");
    b.setAttribute("aria-checked", String(active));
    return b;
  }

  function historyAction(n) {
    if (!scope && n.op.for_loop && lookup(n.op.for_loop.body))
      action("collect-values", t("反復の値を収集", "Collect iteration values"), () => openCollection(n));
    if (!canShowLoopHistory(n)) return;
    action("loop-history", t("反復履歴を表示", "Show iteration history"), () => {
      try {
        showLoopHistory(n);
      } catch (error) {
        fail(error.message);
      }
    });
  }

  function arrayLoopAction(n) {
    // An incomplete draft can have no inferred type. Keep its other actions available.
    try {
      if (typeOf(current(), n.id) !== "array") return;
    } catch {
      return;
    }
    action("array-loop-limit", t("上限を指定して配列を積算", "Sum array with a limit"), () => openArrayLimit(n));
    action("array-loop", t("配列を For で積算", "Sum array in For loop"), () => {
      try {
        addArraySumLoop(n.id);
      } catch (error) {
        fail(error.message);
      }
    });
  }

  function pairLoopActions() {
    if (selected.size !== 2) return;
    const ids = [...selected], sources = ids.map(id => node(id));
    try {
      if (!ids.every(id => typeOf(current(), id) === "array")) return;
    } catch {
      return;
    }
    function create(shortest) {
      if (selected.size !== 2 || !ids.every((id, i) =>
          selected.has(id) && node(id) === sources[i])) return;
      try {
        addPairLoop(ids, shortest);
      } catch (error) {
        fail(error.message);
      }
    }
    action("pair-loop", t("2配列の積和を For で計算", "Dot product in For loop"), () => create(false));
    action("pair-loop-shortest", t("短い方に合わせて積和を計算", "Dot product using shorter length"), () => create(true));
  }

  function nodeMenu(n) {
    if (!selected.has(n.id)) select([n.id]);
    pairLoopActions();
    if (selected.size === 1) {
      addDiagramLocate(action, n);
      const k = op(n),
        target = isBranch(k) ? branchNavigationTarget(n) : lookup(n.op.call);
      if (
        target ||
        ["for_loop", "while_loop", "sequence", "case"].includes(k)
      ) {
        action("open", t("内部を開く", "Open inside"), () => {
          if (isBranch(k)) return openBranchFrame(n, target);
          if (k === "call") return openCallFrame(n, target);
          if (target) go(defs().indexOf(target) + 1);
          else openFrame(n);
        });
      }
      callHelpAction(action, n);
      historyAction(n);
      arrayLoopAction(n);
      action("rename", t("ラベルを編集", "Edit label"), rename, "F2");
    }
    debugAction("breakpoint", n);
    debugAction("probe", n);
    divider();
    if (selected.size > 1)
      action("align-left", t("左揃え", "Align left"), alignLeft);
    action(
      "duplicate",
      t("内部配線ごと複製", "Duplicate with internal wires"),
      duplicate,
      modifier + "D",
    );
    action("extract", t("サブグラフ化", "Extract subgraph"), extract);
    action("wrap-for", t("For ループで囲む", "Wrap in For loop"), () => openLoopWrap("for_loop"));
    action("wrap-branch", t("ケース分岐で囲む", "Wrap in a case structure"), () => openBranchWrap());
    action("wrap-sequence", t("順次領域で囲む", "Wrap in a sequence"), () => openSequenceWrap());
    action("wrap-while", t("While ループで囲む", "Wrap in While loop"), () => openLoopWrap("while_loop"));
    divider();
    action("delete", t("削除", "Delete"), remove, "Del");
  }

  function outputMenu(n) {
    callHelpAction(action, n);
    historyAction(n);
    arrayLoopAction(n);
    const consumers = nodes().filter((other) => other.inputs?.includes(n.id));
    const armed = wire === n.id;
    debugAction("probe", n);
    action(
      "wire",
      armed
        ? t("配線を中止", "Cancel wiring")
        : t("ここから配線", "Start wire"),
      () => {
        wire = armed ? null : n.id;
        draw();
      },
    );
    action("display", t("表示ノードを接続", "Connect display"), () => {
      change(() => {
        const id = uid("display"),
          m = positions(),
          p = m.get(n.id);
        const x = p.x + 234;
        let y = p.y;
        while (
          y < p.y + 120 * (nodes().length + 1) &&
          nodes().some((other) => {
            const pos = m.get(other.id);
            return (
              Math.abs(pos.x - x) < 190 &&
              pos.y < y + 108 &&
              pos.y + height(other) > y - 16
            );
          })
        )
          y += 120;
        nodes().push({ id, op: "display", inputs: [n.id] });
        m.set(id, { x, y });
        storePositions(m);
        selected = new Set([id]);
      });
    });
    if (!consumers.length) return;
    divider();
    action("consumers", t("接続先を選択", "Select consumers"), () =>
      select(consumers.map((other) => other.id)),
    );
    action(
      "disconnect-all",
      t("出力の配線をすべて解除", "Disconnect output wires"),
      () => {
        change(() => {
          for (const other of consumers) {
            disconnectInputs(other, id => id === n.id);
          }
        });
      },
    );
  }

  function inputMenu(n, i) {
    callHelpAction(action, n);
    const id = n.inputs?.[i];
    const producer = id && node(id);
    if (producer) debugAction("probe", producer, { owner: n, index: i });
    if (producer) action("route", t("配線経路を編集", "Edit wire route"), () => editWireRoute(n, i));
    if (wire && wire !== n.id && wire !== id)
      action("connect", t("ここに接続", "Connect here"), () =>
        connect(n, i, wire),
      );
    if (producer)
      action("source", t("接続元を選択", "Select source") + " · " + id, () =>
        select([id]),
      );
    action("disconnect", t("配線を解除", "Disconnect"), () =>
      connect(n, i, ""),
    ).disabled = !id;
    action("inspect", t("入力を確認", "Inspect inputs"), () => select([n.id]));
  }

  function background(x, y) {
    const rect = canvas.getBoundingClientRect();
    const insert = (k) =>
      add(
        k,
        (x - rect.left - dx) / scale - 87,
        (y - rect.top - dy) / scale - 46,
      );
    diagramPalette(menu, insert, close);
    for (const k of ["constant", "display"])
      action("add-" + k, t(title(k) + "を追加", "Add " + title(k)), () =>
        insert(k),
      );
    action("add-annotation", t("注釈を追加", "Add annotation"), () => addAnnotation(x, y));
    action("palette", t("ノードを検索", "Find a node"), () => {
      $("search").focus();
      $("search").select();
    });
    divider();
    action(
      "select-all",
      t("すべて選択", "Select all"),
      selectAll,
      modifier + "A",
    ).disabled = !nodes().length;
    action("fit", t("全体を表示", "Fit to view"), fit, "F");
    divider();
    action(
      "undo",
      t("元に戻す", "Undo"),
      () => $("undo").click(),
      modifier + "Z",
    ).disabled = !undo.length;
    action(
      "redo",
      t("やり直す", "Redo"),
      () => $("redo").click(),
      modifier + "Y",
    ).disabled = !redo.length;
  }

  // Test the displayed path in diagram coordinates, including explicit
  // waypoints and curves. A dashed debug stroke remains one continuous target.
  function wireHits(x, y, region) {
    const svg = region ? region.stage.querySelector(":scope > svg") : $("wires");
    const matrix = svg?.getScreenCTM();
    if (!matrix || scale <= 0) return [];
    const point = new DOMPoint(x, y).matrixTransform(matrix.inverse());
    const ctx = document.createElement("canvas").getContext("2d");
    if (!ctx) return [];
    ctx.lineWidth = 9 / scale;
    ctx.lineJoin = "round";
    const hits = new Map();
    const byId = new Map();
    const list = region ? region.body.graph.nodes : nodes();
    for (const n of list) byId.set(n.id, byId.has(n.id) ? null : n);
    for (const edge of svg.querySelectorAll(":scope > path[data-source][data-target][data-index]")) {
      const {source, target, index} = edge.dataset;
      const producer = byId.get(source), owner = byId.get(target);
      if (hits.has(source) || !producer || owner?.inputs?.[index] !== source) continue;
      if (ctx.isPointInStroke(new Path2D(edge.getAttribute("d")), point.x, point.y))
        hits.set(source, {producer, owner, index:Number(index), region, sourceId:source, targetId:target});
    }
    // Order wires and missing-input stubs are not empty canvas. The SVG
    // ignores pointer events so check these strokes in local coordinates too.
    if (region && !hits.size) {
      for (const edge of svg.querySelectorAll(":scope > path.order,:scope > path.missingSource")) {
        if (ctx.isPointInStroke(new Path2D(edge.getAttribute("d")), point.x, point.y))
          return null;
      }
    }
    return [...hits.values()];
  }

  function wireMenu(hits) {
    for (const [i, hit] of hits.entries()) {
      if (i) divider();
      for (const kind of ["probe", "breakpoint"]) {
        const b = debugAction(kind, hit.producer, hit);
        b.dataset.wireSource = hit.producer.id;
        if (hits.length > 1) b.querySelector("kbd")?.remove();
      }
    }
  }

  function show(x, y, n, pin, hits = []) {
    close();
    const output = pin?.classList.contains("out");
    const index = Number(pin?.dataset.index);
    if (hits.length) wireMenu(hits);
    else if (pin) {
      if (output) outputMenu(n);
      else inputMenu(n, index);
    } else if (n) nodeMenu(n);
    else background(x, y);
    const region = hits[0]?.region;
    const caption = region
      ? t("配線の接続元", "Wire sources") + " · " + region.body.id + " @" + region.body.version +
        (exclusivelyOwnsRegion(region.caller, region.body) ? "" :
          t("（設定は全呼出元に共通）", " (Settings shared by all callers)"))
      : hits.length ? t("配線の接続元", "Wire sources") : !n
      ? t("キャンバス", "Canvas")
      : pin
        ? (output
            ? t("出力", "Output")
            : t("入力", "Input") + " #" + (index + 1)) +
          " · " +
          n.id
        : selected.size > 1
          ? selected.size + t(" 個を選択中", " selected")
          : title(op(n)) + " · " + n.id;
    present(x, y, caption);
  }

  function present(x, y, caption) {
    menu.setAttribute("aria-label", caption);
    const heading = el(menu, "small", caption);
    heading.title = caption;
    menu.prepend(heading);
    menu.hidden = false;
    menu.scrollTop = 0;
    menu.style.left =
      Math.max(6, Math.min(x, innerWidth - menu.offsetWidth - 6)) + "px";
    menu.style.top =
      Math.max(6, Math.min(y, innerHeight - menu.offsetHeight - 6)) + "px";
    menu.querySelector("#diagramSearch, button:enabled")?.focus({ preventScroll: true });
  }

  function regionPalette(e, stage, caller, body) {
    const view = stage.closest(".loopDiagram,.branchStage");
    const point = innerPoint(stage, e);
    function ready() {
      return stage.isConnected && !job && !dbg.worker && !wire && !drag &&
        !stage.closest(".choosingInnerWire") && !document.querySelector("dialog[open],.innerMovePreview,.innerDragPreview") &&
        displayedRegionBody(caller) === body && canEditRegionBody(caller, body);
    }
    if (!point || !ready()) return;
    close();
    diagramPalette(menu, kind => {
      if (ready()) placeInnerNode(view, caller, body, kind, point);
    }, close, body);
    present(e.clientX, e.clientY, caller.id + " › " + body.id + " @" + body.version);
  }

  let composingPress = false;
  canvas.addEventListener("pointerdown", () => { composingPress = composing; }, true);
  // Region containers consume context menus, so inspect their SVGs in capture.
  // Leave buttons, including child nodes and pins, to their own handlers.
  canvas.addEventListener("contextmenu", e => {
    const view = e.target.closest(".loopDiagram, .branchStage");
    if (!view || e.target.closest("button, .order, .missingSource") ||
        e.defaultPrevented || wire || drag || job || dbg.state === "running" ||
        composingPress || composing || e.isComposing || $("caseFrame") || !diagramActive() ||
        view.closest(".choosingInnerWire") || view.querySelector(".choosingInnerWire") ||
        document.querySelector("dialog[open]")) return;
    const stage = view.querySelector(".loopDiagramStage,.branchDiagram") || view;
    const caller = expandedLoop, body = displayedRegionBody(caller);
    if (!body || uniqueBranchTarget(ref(body)) !== body) return;
    const hits = wireHits(e.clientX, e.clientY, {stage, caller, body});
    if (!hits) return;
    e.preventDefault();
    e.stopPropagation();
    if (hits.length) show(e.clientX, e.clientY, null, null, hits);
    else regionPalette(e, stage, caller, body);
  }, true);
  canvas.addEventListener("contextmenu", (e) => {
    const blocked = composingPress;
    composingPress = false;
    if (blocked) return;
    if ($("caseFrame") || composing || !diagramActive()) return;
    if (e.target.closest("input,textarea,select,[contenteditable]")) return;
    e.preventDefault();
    const card = e.target.closest(".node");
    show(
      e.clientX,
      e.clientY,
      card && node(card.dataset.id),
      e.target.closest(".pin"),
      card || wire || drag || e.target.closest(".loopBorder") ? [] : wireHits(e.clientX, e.clientY),
    );
  });
  document.addEventListener(
    "pointerdown",
    (e) => {
      if (!menu.hidden && !menu.contains(e.target)) close();
    },
    true,
  );
  window.addEventListener("blur", close);
  window.addEventListener("resize", close);
  canvas.addEventListener("wheel", close);

  document.addEventListener(
    "keydown",
    (e) => {
      // Dispatch before the parent shortcuts. Removing the focused result
      // must not leave Delete or Ctrl+D targeting the parent selection.
      if (!menu.hidden && e.target.closest?.("#diagramPalette[data-region]") &&
          !composing && !e.isComposing && e.keyCode !== 229 && !e.defaultPrevented) {
        if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          close();
          $("nodes").querySelector(".loopAddNode")?.focus({preventScroll:true});
          return;
        }
        if (e.target.closest("button") &&
            !["ArrowDown","ArrowUp","Home","End","Delete","Backspace"].includes(e.key)) {
          e.stopPropagation();
          return;
        }
      }
      if (
        $("caseFrame") ||
        composing ||
        e.isComposing ||
        e.keyCode === 229 ||
        !diagramActive() || e.target.closest?.("#dashboard") ||
        e.defaultPrevented ||
        e.target.closest?.("input,textarea,select,dialog,[contenteditable],.loopExpand,.loopBodyNode,.inlineCaseBody,.inlineBranchBody,.inlineSequenceBody,.sequencePages,.loopHistoryButton,.loopCollectButton,.loopStopButton,.loopIterationButton,.loopConstantEdit,.loopTarget,.innerOutput,.innerInput,.innerTerminal,.loopAddNode") ||
        document.querySelector("dialog[open]")
      )
        return;
      if (
        e.key === "F9" &&
        !e.altKey &&
        !e.ctrlKey &&
        !e.metaKey &&
        !e.shiftKey
      ) {
        if (!menu.hidden && menu.querySelectorAll('[data-wire-source][data-action="breakpoint"]').length > 1) {
          e.preventDefault();
          return;
        }
        const item = menu.hidden
          ? null
          : menu.querySelector('[data-action="breakpoint"]');
        const target = selected.size === 1 && node([...selected][0]);
        if (item || (menu.hidden && target)) {
          e.preventDefault();
          if (e.repeat) return;
          if (item) item.click();
          else debugToggle("breakpoint", debugGraph(), target.id);
        }
        return;
      }
      if (!menu.hidden) {
        if (menu.querySelector("[data-wire-source]") && (e.key === "Delete" || e.key === "Backspace")) {
          e.preventDefault();
          return;
        }
        if ($("diagramPalette") && (e.key === "Delete" || e.key === "Backspace")) {
          e.preventDefault();
          $("diagramSearch").focus();
          return;
        }
        const buttons = [...menu.querySelectorAll("button:enabled")];
        const index = buttons.indexOf(document.activeElement);
        const next = {
          ArrowDown: (index + 1) % buttons.length,
          ArrowUp: (index + buttons.length - 1) % buttons.length,
          Home: 0,
          End: buttons.length - 1,
        }[e.key];
        if (Number.isInteger(next)) {
          e.preventDefault();
          buttons[next].focus();
          return;
        }
        if (e.key === "Enter" || e.key === " ") return;
        close();
      }
      if (e.altKey || e.repeat) return;
      if ((e.ctrlKey || e.metaKey) && !e.shiftKey) {
        const key = e.key.toLowerCase();
        if (key === "a" || (key === "d" && selected.size)) {
          e.preventDefault();
          if (key === "a") selectAll();
          else duplicate();
        }
      } else if (e.key === "F2" && selected.size === 1) {
        e.preventDefault();
        rename();
      } else if (e.key === "F10" && e.shiftKey) {
        e.preventDefault();
        const card = $("nodes").querySelector(".node.selected");
        const rect = (card || canvas).getBoundingClientRect();
        show(
          rect.left + rect.width / 2,
          rect.top + rect.height / 2,
          card && node(card.dataset.id),
        );
      }
    },
    true,
  );
})();

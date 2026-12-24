// This target adds a new argument, so it must not be a numbered .pin.
function drawLoopInlet(card, n, indexed = false) {
  const source = wire;
  const inlet = el(card, "button", indexed ? t("要素入力", "Elements") : t("＋ 固定入力", "+ Fixed input"),
    indexed ? "loopIndexInlet" : "loopInlet");
  inlet.type = "button";
  inlet.dataset.role = indexed ? "elements" : "fixed";
  const help = indexed ? t(
    "配列の要素を順番に取り出します。元の回数定数と配列長の小さい方が上限です。",
    "Read one element per iteration, up to the original constant count or the array length, whichever is smaller."
  ) : t(
    "親グラフの出力をここに配線すると、すべての反復で同じ値を使う入力を追加できます。",
    "Wire a parent output here to add an input whose value stays the same across iterations."
  );
  inlet.title = help;
  inlet.setAttribute("aria-description", help);
  if (wire) inlet.classList.add("armed");

  function accept(e) {
    if (e.defaultPrevented || composing || drag || !inlet.isConnected || !loopExpanded(n)) return;
    if (!wire) {
      $("hint").textContent = help;
      return;
    }
    try {
      if (indexed) {
        if (wire !== source || job || dbg.worker || scope || document.querySelector("dialog[open]")) return;
        addIndexedLoopInput(n, source);
      } else addFixedLoopInput(n, wire);
    } catch (error) {
      fail(error.message);
    }
  }

  inlet.onpointerdown = inlet.ondblclick = e => e.stopPropagation();
  // Releasing on the target completes both a drag and a two-click wire.
  // A press that ended an IME composition must not count as a release.
  inlet.onpointerup = e => {
    if (e.button === 0 && !composingPresses.has(inlet)) accept(e);
  };
  inlet.onclick = e => {
    e.stopPropagation();
    if (e.detail === 0) accept(e); // keyboard or assistive activation
  };
}

// These are destinations on child nodes. They do not occupy parent pin indices.
function drawLoopTargets(stage, block, loop, child) {
  const types = loopTargetTypes(child);
  if (!types) return;
  const source = wire;
  for (const [index, type] of types.entries()) {
    if (index < (child.inputs?.length ?? 0) && child.inputs[index] !== "") continue;
    const target = el(stage, "button", String(index + 1), "loopTarget");
    target.type = "button";
    target.dataset.bodyId = child.id;
    target.dataset.index = index;
    target.style.left = Math.max(0, parseFloat(block.style.left) - 9) + "px";
    target.style.top = (parseFloat(block.style.top) +
      (index + 0.5) * parseFloat(block.style.height) / types.length - 10) + "px";
    target.title = child.id + " · " + t("固定入力を接続", "Connect fixed input") +
      " #" + (index + 1) + " · " + type;
    target.setAttribute("aria-label", target.title);
    function connectTarget(e) {
      if (composing || drag || e.defaultPrevented || !target.isConnected ||
          !source || wire !== source || !loopExpanded(loop)) return;
      try {
        addFixedLoopInput(loop, source, {child, index});
      } catch (error) {
        fail(error.message);
      }
    }
    target.onpointerdown = target.ondblclick = e => e.stopPropagation();
    target.onpointerup = e => {
      if (e.button === 0 && !composingPresses.has(target)) connectTarget(e);
    };
    target.onclick = e => {
      e.stopPropagation();
      if (e.detail === 0) connectTarget(e);
    };
  }
}

// Keep the destructive action separate from the wire drop target.
function drawLoopRemoveInput(card, n, body) {
  if (wire || !canRemoveLoopInput(n)) return;
  const id = params(body).at(-1).id;
  const label = t("末尾を削除", "Remove last");
  const remove = el(card, "button", label, "loopRemoveInput");
  remove.type = "button";
  remove.title = t("未使用の固定入力と配線を削除 · ", "Remove unused fixed input and wire · ") + id;
  remove.setAttribute("aria-label", remove.title);
  remove.onpointerdown = remove.ondblclick = e => e.stopPropagation();
  remove.oncontextmenu = remove.ondrop = e => {
    e.stopPropagation();
    e.preventDefault();
  };
  remove.onclick = e => {
    e.stopPropagation();
    if (e.defaultPrevented || composing || drag || wire || job || !remove.isConnected ||
        !loopExpanded(n) || frameTarget(n, 0) !== body || params(body).at(-1)?.id !== id ||
        $("caseFrame") || !$("dashboard").hidden || document.querySelector("dialog[open]")) return;
    try {
      removeLoopInput(n);
    } catch (error) {
      fail(error.message);
    }
  };
}

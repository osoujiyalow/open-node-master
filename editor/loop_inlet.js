// This target adds a new argument, so it must not be a numbered .pin.
function drawLoopInlet(card, n) {
  const inlet = el(card, "button", t("＋ 固定入力", "+ Fixed input"), "loopInlet");
  inlet.type = "button";
  inlet.dataset.role = "fixed";
  const help = t(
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
      addFixedLoopInput(n, wire);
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

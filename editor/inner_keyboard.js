// Bind after the button title and accessible name are set, on editable frames only.
function bindInnerKeyboard(b, loop, body, child) {
  const hint = t("Alt＋矢印キーで4pxずつ移動", "Alt + arrow keys to move by 4 px");
  b.title += " · " + hint;
  b.setAttribute("aria-description", hint);
  b.setAttribute("aria-keyshortcuts", "Alt+ArrowLeft Alt+ArrowRight Alt+ArrowUp Alt+ArrowDown");
  b.addEventListener("keydown", e => {
    if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || e.defaultPrevented ||
        e.isComposing || composing || e.keyCode === 229) return;
    let x = parseFloat(b.style.left), y = parseFloat(b.style.top);
    switch (e.key) {
      case "ArrowLeft": x -= 4; break;
      case "ArrowRight": x += 4; break;
      case "ArrowUp": y -= 4; break;
      case "ArrowDown": y += 4; break;
      default: return;
    }
    // Reserve Alt+Left/Right even when movement is blocked (browser history).
    e.preventDefault();
    e.stopPropagation();
    if (!b.isConnected || b.matches(":active") || composingPresses.has(b) ||
        b.closest(".choosingInnerWire") || document.querySelector(".innerMovePreview,.innerDragPreview") ||
        frameTarget(loop, 0) !== body) return;
    try {
      // moveInnerBlock rechecks ownership and execution state, then restores
      // the diagram scroll after the synchronous redraw.
      moveInnerBlock(loop, body, child, x, y);
      if (!b.isConnected) {
        const next = Array.from($("nodes").querySelectorAll(".loopBodyNode"))
          .find(button => button.dataset.bodyId === child.id);
        next?.focus({preventScroll:true});
        const view = next?.closest(".loopDiagram");
        if (view) {
          const stage = next.parentElement;
          const left = stage.offsetLeft + next.offsetLeft;
          const top = stage.offsetTop + next.offsetTop;
          // Scroll only the inner viewport, even when the canvas is zoomed.
          view.scrollLeft = Math.min(left, Math.max(view.scrollLeft, left + next.offsetWidth - view.clientWidth));
          view.scrollTop = Math.min(top, Math.max(view.scrollTop, top + next.offsetHeight - view.clientHeight));
        }
      }
    } catch (error) {
      fail(error.message);
    }
  });
}

function drawLoopReset(header, toggle, loop, body) {
  const key = libraryKey(body);
  const saved = project.layout.loopPositions?.[key];
  if (!saved || typeof saved !== "object" || Array.isArray(saved) || !Object.keys(saved).length) return;
  const reset = el(header, "button", t("自動配置", "Auto layout"), "loopResetLayout");
  header.insertBefore(reset, toggle);
  reset.type = "button";
  reset.title = t("この枠内の手動配置を解除", "Restore automatic positions in this frame");
  reset.disabled = !!wire;
  reset.onpointerdown = reset.ondblclick = e => e.stopPropagation();
  reset.oncontextmenu = e => { e.stopPropagation(); e.preventDefault(); };
  reset.onclick = e => {
    e.stopPropagation();
    if (e.defaultPrevented || composing || wire || drag || job || dbg.worker || !reset.isConnected ||
        reset.closest(".choosingInnerWire") || document.querySelector("dialog[open],.innerMovePreview,.innerDragPreview") ||
        !canEditInnerLoop(loop, body) || project.layout.loopPositions?.[key] !== saved) return;
    change(() => { delete project.layout.loopPositions[key]; });
    $("nodes").querySelector(".inlineLoop .loopExpand")?.focus({preventScroll:true});
  };
}

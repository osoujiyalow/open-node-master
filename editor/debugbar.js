"use strict";

// Each shortcut goes through the same state checks as its button.
const debugTools = [
  ["start", "開始", "Start", "F5", "M5 3L16 10L5 17Z"],
  ["continue", "続行", "Continue", "F5", "M3 4L13 10L3 16Z M16 4V16"],
  [
    "into",
    "ステップイン",
    "Step into",
    "F11",
    "M10 2V12M5 7L10 12L15 7M6 17H14",
  ],
  [
    "over",
    "ステップオーバー",
    "Step over",
    "F10",
    "M2 11C3 2 16 2 17 11M12 8L17 11L18 5M6 17H14",
  ],
  [
    "out",
    "ステップアウト",
    "Step out",
    "Shift+F11",
    "M10 13V3M5 8L10 3L15 8M6 17H14",
  ],
  ["pause", "一時停止", "Pause", "", "M7 4V16M13 4V16"],
  ["stop", "停止", "Stop", "Shift+F5", "M4 4H16V16H4Z"],
];

function debugEnabled(action) {
  switch (action) {
    case "start":
      return !["running", "paused"].includes(dbg.state) && !job;
    case "pause":
      return dbg.state === "running";
    case "stop":
      return dbg.state === "running" || dbg.state === "paused";
    default:
      return dbg.state === "paused";
  }
}

function debugSetOpen(open) {
  if (composing || !focusDebugDiagram() || (!open && debugEnabled("stop")))
    return;
  dbg.open = open;
  renderDebug();
  fit();
}

function debugDispatch(action) {
  if (composing || !focusDebugDiagram() || !debugEnabled(action)) return;
  if (!dbg.open) debugSetOpen(true);
  debugCommand(action);
}

// Keep the three controls in place across the panel, diagram and split view.
function syncExecutionTools() {
  // Save, validation failures and debugger stop can finish without a draw.
  if (expandedLoop && (isBranch(op(expandedLoop)) || op(expandedLoop) === "sequence")) {
    for (const edit of $("nodes").querySelectorAll(".branchDiagram .loopConstantEdit"))
      edit.disabled = !!(job || dbg.worker || wire);
  }
  const run = $("run"), stop = $("toolbarStop"), pause = $("toolbarPause");
  const active = debugEnabled("stop"), resume = dbg.state === "paused" || !!job?.pauseTicket;
  const canPause = active || (job?.cooperative && !job.stopping);
  $("executionTools").setAttribute("aria-label", t("実行操作", "Execution controls"));
  run.dataset.busy = String(!!job);
  const runLabel = job ? t("停止", "Stop") : t("実行", "Run");
  if (run.textContent !== runLabel) run.textContent = runLabel;
  stop.disabled = !job && !active;
  stop.title = t("停止", "Stop");
  stop.setAttribute("aria-label", stop.title);
  pause.disabled = !canPause || !!job?.pausePending;
  pause.dataset.resume = String(resume);
  const label = job?.pausePending ? t("一時停止待ち", "Pausing") :
    resume ? t("続行", "Continue") : t("一時停止", "Pause");
  pause.setAttribute("aria-label", label);
  pause.title = canPause ? label : t("一時停止は対応する通常実行とデバッグ実行で使えます",
    "Pause is available for supported runs and debugging");
  pause.querySelector("path").setAttribute("d", resume ?
    "M4 3L16 10L4 17Z" : "M4 3h4v14H4zM12 3h4v14h-4z");
}

function renderDebugBar() {
  syncExecutionTools();
  const toggle = $("debugToggle"),
    bar = $("debugBar");
  const active = debugEnabled("stop");
  if (active) dbg.open = true;
  toggle.textContent = t("デバッグ", "Debug");
  toggle.setAttribute("aria-expanded", String(dbg.open));
  toggle.setAttribute("aria-controls", bar.id);
  toggle.disabled = active;
  toggle.onclick = () => debugSetOpen(!dbg.open);
  bar.hidden = !dbg.open;
  if (!dbg.open) return;

  // Keep toolbar buttons in place so keyboard focus survives stepping.
  const language = t("ja", "en");
  if (bar.lang !== language || !bar.firstElementChild) {
    bar.lang = language;
    bar.replaceChildren();
    const controls = el(bar, "div", undefined, "debug-tools");
    controls.setAttribute("role", "group");
    controls.setAttribute("aria-label", toggle.textContent);
    for (const [action, ja, en, key, shape] of debugTools) {
      const control = button(controls, "", () => debugDispatch(action));
      control.id = "debug" + action[0].toUpperCase() + action.slice(1);
      control.dataset.command = action;
      const label = t(ja, en);
      control.setAttribute("aria-label", label);
      if (key) control.setAttribute("aria-keyshortcuts", key);
      const tip =
        action === "start"
          ? t("最初のノードで一時停止", "Pause at the first node")
          : label;
      control.title = tip + (key ? "  ·  " + key : "");
      const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
      svg.setAttribute("viewBox", "0 0 20 20");
      svg.setAttribute("aria-hidden", "true");
      const path = document.createElementNS(svg.namespaceURI, "path");
      path.setAttribute("d", shape);
      svg.append(path);
      control.append(svg);
      el(control, "span", label, "debug-long");
      const short = {
        into: t("入る", "Into"),
        over: t("次へ", "Over"),
        out: t("戻る", "Out"),
      }[action];
      if (short) el(control, "span", short, "debug-short");
    }
    const calls = button(controls,t("呼び出し履歴","Call history"),openCalls);
    calls.id = "callsOpen";
    calls.setAttribute("aria-haspopup","dialog");
    const info = el(bar, "div", undefined, "debug-info");
    info.setAttribute("role", "status");
    el(info, "b").id = "debugState";
    el(info, "span").id = "debugPath";
    el(info, "b").id = "debugNode";
  }
  for (const control of bar.querySelectorAll("[data-command]"))
    control.disabled = !debugEnabled(control.dataset.command);
  bar.dataset.state = dbg.state;
  $("debugState").textContent = {
    idle: t("待機中", "Ready"),
    running: t("実行中", "Running"),
    paused: t("一時停止中", "Paused"),
    done: t("完了", "Completed"),
    stopped: t("停止済み", "Stopped"),
    error: t("エラー", "Error"),
  }[dbg.state];
  const location = $("debugPath");
  location.textContent = dbg.at
    ? dbg.at.path
    : dbg.state === "idle"
      ? t("F5 で最初のノードまで実行", "F5 to pause at the first node")
      : "";
  location.title = location.textContent;
  const node = $("debugNode");
  node.textContent = dbg.at
    ? t("深さ ", "Depth ") + dbg.at.depth + " · #" + dbg.at.frame
    : "";
  node.title = node.textContent;
}

document.addEventListener("keydown", (event) => {
  if (
    event.defaultPrevented ||
    event.isComposing ||
    composing ||
    event.keyCode === 229 ||
    event.altKey ||
    event.metaKey ||
    event.ctrlKey ||
    !diagramActive() || event.target.closest?.("#dashboard") ||
    event.target.isContentEditable ||
    event.target.closest?.("input, textarea, select, dialog") ||
    document.querySelector("dialog[open]")
  )
    return;
  const shortcut = (event.shiftKey ? "Shift+" : "") + event.key;
  const tool = debugTools.find(
    ([action, , , key]) => key && key === shortcut && debugEnabled(action),
  );
  // Never reload the project with F5 during a run.
  if (
    tool ||
    event.key === "F5" ||
    (dbg.open && debugTools.some((tool) => tool[3] === shortcut))
  )
    event.preventDefault();
  if (tool && !event.repeat) debugDispatch(tool[0]);
});

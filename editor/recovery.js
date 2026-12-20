// One atomic write rotates the retained snapshots. If storage is full, the
// previous list stays intact; never clear it to make room for a new project.
const recoveryKey = "onm.recovery.v1";
const recoveryLimit = 5;
let recoveryTimer = null;
let recoveryIssue = null;
let recoveryEntries = [];
let recoveryInitialized = false;

function readRecovery() {
  const raw = localStorage.getItem(recoveryKey);
  if (raw === null) return [];
  const entries = JSON.parse(raw);
  if (
    !Array.isArray(entries) ||
    entries.some(
      (entry) =>
        !entry ||
        typeof entry.name !== "string" ||
        typeof entry.json !== "string" ||
        !Number.isFinite(new Date(entry.time).getTime()) ||
        typeof entry.time !== "number",
    )
  )
    throw new SyntaxError("Invalid snapshot list");
  return entries;
}

function recoveryError(error) {
  if (error instanceof SyntaxError) return "invalid";
  return error.name === "QuotaExceededError" ? "quota" : "unavailable";
}

function refreshRecovery() {
  recoveryInitialized = true;
  try {
    recoveryEntries = readRecovery();
    recoveryIssue = null;
  } catch (error) {
    recoveryEntries = [];
    recoveryIssue = recoveryError(error);
  }
  updateRecovery();
}

function scheduleRecovery() {
  if (!dirty) return;
  clearTimeout(recoveryTimer);
  const timer = setTimeout(() => {
    if (timer === recoveryTimer) flushRecovery();
  }, 600);
  recoveryTimer = timer;
  updateRecoveryStatus();
}

function flushRecovery() {
  if (recoveryTimer === null) return;
  clearTimeout(recoveryTimer);
  recoveryTimer = null;
  try {
    const json = str(project);
    const entries = readRecovery();
    const latest = entries[0];
    if (!latest || latest.name !== name || latest.json !== json) {
      entries.unshift({ name, time: Date.now(), json });
      entries.splice(recoveryLimit);
      localStorage.setItem(recoveryKey, str(entries));
    }
    recoveryEntries = entries;
    recoveryIssue = null;
  } catch (error) {
    recoveryIssue = recoveryError(error);
  }
  updateRecovery();
}

function recoveryLoaded() {
  // load() already flushed the outgoing project. A freshly loaded example or
  // file must not enter the list just because the previous project was dirty.
  clearTimeout(recoveryTimer);
  recoveryTimer = null;
  updateRecoveryStatus();
}

function deleteRecovery(entry) {
  const promptText = entry
    ? t("この復元用データを削除しますか？", "Delete this snapshot?") +
      "\n" +
      entry.name
    : t(
        "読み取れない復元履歴をすべて削除しますか？",
        "Delete all unreadable recovery history?",
      );
  if (!confirm(promptText)) return;
  try {
    // Re-read after the prompt: another tab could have inserted a newer row.
    if (entry) {
      const entries = readRecovery().filter(
        (other) =>
          other.time !== entry.time ||
          other.name !== entry.name ||
          other.json !== entry.json,
      );
      if (entries.length) localStorage.setItem(recoveryKey, str(entries));
      else localStorage.removeItem(recoveryKey);
    } else {
      // Never wipe a list that has since been repaired or replaced.
      try {
        readRecovery();
      } catch (error) {
        if (!(error instanceof SyntaxError)) throw error;
        localStorage.removeItem(recoveryKey);
      }
    }
    refreshRecovery();
  } catch (error) {
    recoveryIssue = recoveryError(error);
    updateRecoveryStatus();
  }
}

function updateRecoveryStatus() {
  const badge = $("recoveryCount");
  if (badge) {
    badge.textContent = recoveryIssue ? "!" : String(recoveryEntries.length);
    badge.classList.toggle("error", !!recoveryIssue);
  }
  const status = $("recoveryStatus");
  if (!status) return;
  status.classList.toggle("error", !!recoveryIssue);
  const messages = {
    invalid: t(
      "復元履歴を読み取れません。上書きせずに保持しました。",
      "Unreadable history. Existing data was kept.",
    ),
    quota: t(
      "容量不足で自動保存できません。ファイルに保存してください。",
      "Storage full. Save to a file instead.",
    ),
    unavailable: t(
      "ブラウザーに保存できません。ファイルに保存してください。",
      "Browser storage unavailable. Save to a file instead.",
    ),
  };
  status.textContent =
    messages[recoveryIssue] ||
    (recoveryTimer !== null
      ? t("自動保存待ち…", "Autosave pending…")
      : t(
          "このブラウザーに直近5件を自動保存",
          "Last 5 snapshots in this browser",
        ));
}

function updateRecovery() {
  updateRecoveryStatus();
  const list = $("recoveryList");
  if (!list) return;
  list.replaceChildren();
  if (recoveryIssue === "invalid") {
    button(
      list,
      t("復元履歴を削除", "Clear unreadable history"),
      () => deleteRecovery(null),
      "recoveryDelete",
    );
    return;
  }
  if (!recoveryEntries.length && !recoveryIssue)
    el(list, "small", t("復元用データはありません", "No snapshots yet"));
  for (const entry of recoveryEntries) {
    const row = el(list, "div", undefined, "recoveryItem");
    const stamp = new Date(entry.time).toLocaleString(t("ja-JP", "en-GB"));
    const label = el(row, "b", entry.name);
    label.title = entry.name;
    el(row, "small", stamp);
    const controls = el(row, "div", undefined, "recoveryActions");
    const restore = button(
      controls,
      t("復元", "Restore"),
      () => {
        const buffer = new TextEncoder().encode(entry.json).buffer;
        openProjectBuffer(buffer, entry.name, true);
      },
      "recoveryRestore",
    );
    const remove = button(
      controls,
      t("削除", "Delete"),
      () => deleteRecovery(entry),
      "recoveryDelete",
    );
    for (const b of [restore, remove])
      b.setAttribute(
        "aria-label",
        b.textContent + " · " + entry.name + " · " + stamp,
      );
  }
}

function renderRecovery(container) {
  if (!recoveryInitialized) refreshRecovery();
  container.querySelector("#recovery")?.remove();
  const box = el(container, "div");
  box.id = "recovery";
  const status = el(box, "small");
  status.id = "recoveryStatus";
  status.setAttribute("role", "status");
  el(box, "div").id = "recoveryList";
  updateRecovery();
}

window.addEventListener("pagehide", flushRecovery);
window.addEventListener("storage", (event) => {
  if (event.key === null || event.key === recoveryKey) refreshRecovery();
});

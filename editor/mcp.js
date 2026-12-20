"use strict";

// Prepare a stdio client configuration only. Never interpret a path as a command line.
function mcpAbsolute(path) {
  return !/[\x00-\x1f]/.test(path) &&
    /^(?:\/|[a-z]:[\\/]|\\\\[^\\/]+[\\/][^\\/]+[\\/]).*[^\\/]$/i.test(path) &&
    !/(?:^|[\\/])\.{1,2}$/.test(path);
}

function mcpInvalidate() {
  $("mcpError").textContent = "";
  $("mcpStatus").textContent = "";
  $("mcpConfig").value = "";
  $("mcpCopy").disabled = true;
  $("mcpOutput").disabled = !$("mcpEdit").checked;
  for (const field of $("mcpForm").querySelectorAll("[aria-invalid]"))
    field.removeAttribute("aria-invalid");
}

function mcpGenerate(event) {
  event.preventDefault();
  if (composing) return;
  mcpInvalidate();
  const binary = $("mcpBinary").value.trim();
  const source = $("mcpProject").value.trim();
  const ttl = $("mcpTTL").valueAsNumber;
  const output = $("mcpEdit").checked ? $("mcpOutput").value.trim() : "";
  const reject = (id, message) => {
    $("mcpError").textContent = message;
    $(id).setAttribute("aria-invalid", "true");
    $(id).focus();
  };
  const projectPath = path => mcpAbsolute(path) && /[^\\/]\.onm$/i.test(path);
  if (!mcpAbsolute(binary))
    return reject("mcpBinary", t("実行ファイルの絶対パスを入力してください。", "Enter an absolute path to the executable."));
  if (!projectPath(source))
    return reject("mcpProject", t(".onm ファイルの絶対パスを入力してください。", "Enter an absolute path to the .onm project."));
  if (!Number.isInteger(ttl) || ttl < 1 || ttl > 3600)
    return reject("mcpTTL", t("有効期間は1〜3600秒の整数で指定してください。", "Use a whole number of seconds from 1 to 3600."));
  if (output && !projectPath(output))
    return reject("mcpOutput", t("新しい .onm ファイルの絶対パスを入力してください。", "Enter an absolute path to a new .onm file."));
  const pathKey = path => path.startsWith("/") ? path : path.replaceAll("/", "\\").toLowerCase();
  if (output && pathKey(source) === pathKey(output))
    return reject("mcpOutput", t("出力先には元のファイルと異なる名前を指定してください。", "Choose an output path different from the source."));
  const args = ["--project", source];
  if ($("mcpRead").checked) args.push("--read");
  if ($("mcpEdit").checked) args.push("--edit");
  if ($("mcpRun").checked) args.push("--run-revision", "0");
  args.push("--ttl-seconds", String(ttl));
  if (output) args.push("--output", output);
  args.push("--lang", t("ja", "en"));
  $("mcpConfig").value = JSON.stringify({ mcpServers: { onm: { command: binary, args } } }, null, 2);
  $("mcpCopy").disabled = false;
  $("mcpStatus").textContent = ["mcpRead", "mcpEdit", "mcpRun"].some(id => $(id).checked)
    ? t("設定を生成しました。権限とパスを確認してください。", "Config ready. Review the permissions and paths.")
    : t("権限なしの設定です。", "No permissions granted.");
}

async function mcpCopyConfig() {
  const box = $("mcpConfig"), text = box.value;
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    if (text === box.value) $("mcpStatus").textContent = t("コピーしました。", "Copied.");
  } catch {
    if (!$("mcpDialog").open || text !== box.value) return;
    box.focus();
    box.select();
    $("mcpStatus").textContent = t("選択した設定を Ctrl+C または ⌘C でコピーしてください。", "Press Ctrl+C or ⌘C to copy the selected config.");
  }
}

function renderMcp() {
  const dialog = $("mcpDialog");
  const language = t("ja", "en");
  if (dialog.lang === language) return;
  dialog.lang = language;
  for (const [id, ja, english] of [
    ["Title", "MCP 設定", "MCP settings"],
    ["Intro", "この画面は設定を作成するだけです。HTML からサーバーは起動できません。保存済みのプロジェクトを指定し、生成した内容を対応する MCP クライアントの設定に追加してください。",
      "This page generates JSON only. It cannot start a server. Point to a saved project and add the generated entry to a compatible MCP client."],
    ["BinaryLabel", "onm-mcp 実行ファイルの絶対パス", "Absolute path to onm-mcp"],
    ["ProjectLabel", "対象プロジェクトの絶対パス", "Absolute project path"],
    ["Permissions", "権限（初期状態はすべて拒否）", "Permissions · denied by default"],
    ["ReadLabel", "構造の読取 · ID、ラベル、演算名、配線。定数値は除外", "Read structure · IDs, labels, operations and wiring, excluding constant values"],
    ["EditLabel", "編集 · メモリ上で変更し、指定時のみ新規ファイルへ出力", "Edit in memory · optionally write a new file"],
    ["RunLabel", "実行 · 起動時の版 0 のみ。編集後または期限切れで失効", "Run revision 0 repeatedly until edited or expired"],
    ["OutputLabel", "編集時の出力先（任意・新規ファイル）", "New output file · optional with edit"],
    ["TTLLabel", "有効期間（秒）", "Lifetime (s)"],
    ["Generate", "設定を生成", "Generate config"],
    ["ConfigLabel", "クライアント設定", "Client configuration"],
    ["Copy", "コピー", "Copy"],
    ["Risk", "信頼できる実行ファイルだけを指定してください。クライアントは起動のたびに権限を取得します。読取を許可しなくても、実行結果に機密値が含まれる場合があります。保存先には定数を含む全内容が書き出されます。設定にはローカルパスが含まれます。",
      "Use a trusted executable. Grants restart with each server process. Run results can expose sensitive values even without read access. Saving exports the entire project, including constants. This JSON includes local paths."],
  ]) $("mcp" + id).textContent = t(ja, english);
  $("mcpBinary").placeholder = t("C:\\ONM\\onm-mcp.exe", "/usr/local/bin/onm-mcp");
  $("mcpProject").placeholder = t("C:\\ONM\\sample.onm", "/work/sample.onm");
  $("mcpOutput").placeholder = t("C:\\ONM\\edited.onm", "/work/edited.onm");
  $("mcpConfig").placeholder = t("設定を生成すると、ここに JSON が表示されます。", "Generate a config to preview the JSON here.");
  $("mcpOpen").title = $("mcpTitle").textContent;
  $("mcpOpen").onclick = () => { if (!composing) dialog.showModal(); };
  $("mcpClose").setAttribute("aria-label", t("閉じる", "Close"));
  $("mcpClose").onclick = () => dialog.close();
  dialog.onkeydown = event => event.stopPropagation();
  $("mcpForm").oninput = mcpInvalidate;
  $("mcpForm").onsubmit = mcpGenerate;
  $("mcpCopy").onclick = mcpCopyConfig;
  mcpInvalidate();
}

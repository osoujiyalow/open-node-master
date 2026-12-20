"use strict";

const convertMaxBytes = 65536;
const convertSamples = {
  python: "def calculate(x: float) -> float:\n    return x * 2.0 + 2.0\n",
  rust: "fn calculate(x: f64) -> f64 { x * 2.0 + 2.0 }\n",
};

function convertReset() {
  $("convertStatus").textContent = "";
  $("convertError").textContent = "";
  $("convertManifest").textContent = "";
  $("convertReport").hidden = true;
  $("convertOutput").value = "";
  $("convertDownload").disabled = true;
}

function convertBusy(busy) {
  for (const key of ["Language", "Source", "Browse", "File", "Example", "Import", "Export"])
    $("convert" + key).disabled = busy;
  $("convertDialog").setAttribute("aria-busy", String(busy));
}

function convertLabels() {
  const language = $("convertLanguage").selectedOptions[0].textContent;
  $("convertProject").textContent = t("対象 · ", "Project · ") + name + ".onm";
  $("convertImport").textContent = language + " → ONM  " + t("取り込み", "Import");
  $("convertExport").textContent = "ONM → " + language + "  " + t("書き出し", "Export");
  $("convertSource").placeholder = convertSamples[$("convertLanguage").value];
  $("convertDownload").textContent = t("ダウンロード", "Download") +
    ($("convertLanguage").value === "rust" ? " .rs" : " .py");
}

// A closed dialog may still have a file read or a conversion in flight.
// Never let its late result overwrite another session or a different graph.
let convertSession = 0;
async function convertTask(action, file) {
  if (composing || $("convertImport").disabled) return;
  const session = ++convertSession;
  const dialog = $("convertDialog");
  const currentSession = () => session === convertSession && dialog.open;
  convertReset();
  convertBusy(true);
  $("convertStatus").textContent = t("処理中…", "Working…");
  try {
    if (action === "file") {
      if (!/\.(rs|py)$/i.test(file.name))
        throw Error(t(".py または .rs を選択してください。", "Choose a .py or .rs file."));
      if (file.size > convertMaxBytes) throw Error(t("入力上限は 64 KiB です。", "Input limit is 64 KiB."));
      const bytes = await file.arrayBuffer();
      if (!currentSession()) return;
      let source;
      try {
        source = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
      } catch {
        throw Error(t("UTF-8 で保存したファイルを選択してください。", "Choose a UTF-8 encoded file."));
      }
      $("convertLanguage").value = /\.rs$/i.test(file.name) ? "rust" : "python";
      $("convertSource").value = source;
      $("convertStatus").textContent = file.name;
      convertLabels();
      return;
    }

    const language = $("convertLanguage").value;
    const importing = action === "import";
    const source = $("convertSource").value;
    if (importing && !source.trim())
      throw Error(t("取り込むコードを入力してください。", "Enter source code to import."));
    if (importing && new TextEncoder().encode(source).byteLength > convertMaxBytes)
      throw Error(t("入力上限は 64 KiB です。", "Input limit is 64 KiB."));
    const before = project;
    const data = await convertCode(action, language, importing ? source : clone(project));
    if (!currentSession() || project !== before) return;
    if (data.error) throw Error(data.error);
    if (importing) {
      if (!data.project?.graph || !Array.isArray(data.project.graph.nodes))
        throw Error(t("変換結果が無効です。", "Invalid conversion result."));
      if (!replaceOK()) {
        $("convertStatus").textContent = t("取り込みを取り消しました。", "Import cancelled.");
        return;
      }
      load(data.project, "converted-" + language);
      dirty = true;
      scheduleRecovery();
      convertLabels();
      $("convertStatus").textContent = t(
        "取り込み完了。未実行です。図を確認し、必要に応じて保存してください。",
        "Imported without running. Review the diagram and save it if needed.",
      );
    } else {
      if (typeof data.source !== "string" || !data.source.trim())
        throw Error(t("出力コードがありません。", "No source was generated."));
      $("convertOutput").value = data.source;
      $("convertDownload").disabled = false;
      $("convertStatus").textContent = t("コードを生成しました。", "Source generated.");
    }
    $("convertManifest").textContent = data.manifest || "";
    $("convertReport").hidden = !data.manifest;
  } catch (e) {
    if (!currentSession()) return;
    convertReset();
    $("convertError").textContent = e.message || String(e);
  } finally {
    if (currentSession()) convertBusy(false);
  }
}

function convertDownload() {
  const source = $("convertOutput").value;
  if (!source || $("convertDownload").disabled) return;
  const link = document.createElement("a");
  link.download = name + ($("convertLanguage").value === "rust" ? ".rs" : ".py");
  link.href = URL.createObjectURL(new Blob([source], { type: "text/plain;charset=utf-8" }));
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 5000);
}

function renderConvert() {
  const dialog = $("convertDialog");
  const lang = t("ja", "en");
  if (dialog.lang === lang) return;
  dialog.lang = lang;
  for (const [key, ja, english] of [
    ["Open", "変換", "Convert"],
    ["Title", "コード変換", "Code conversion"],
    ["Intro", "関数を貼り付けるか UTF-8 ファイルを開いてください（上限 64 KiB）。対応する関数を取り込むと、現在のプロジェクトが置き換わります。書き出しは現在の ONM プロジェクトが対象です。変換時にコードは実行しません。",
      "Paste code or open a UTF-8 file (64 KiB max). Importing a supported function replaces the current project. Export uses the current ONM project. Conversion never runs the code."],
    ["LanguageLabel", "言語", "Language"],
    ["SourceLabel", "入力コード", "Source input"],
    ["OutputLabel", "生成コード", "Generated source"],
    ["Example", "例を入力", "Use example"],
    ["Browse", "ファイルを開く", "Open file"],
    ["ManifestLabel", "変換記録", "Conversion manifest"],
  ]) $("convert" + key).textContent = t(ja, english);
  $("convertClose").setAttribute("aria-label", t("閉じる", "Close"));
  $("convertOutput").placeholder = t("書き出したコードがここに表示されます。", "Export to preview the generated source here.");
  $("convertOpen").onclick = () => {
    if (composing) return;
    if (job || dbg.worker) return fail(t("実行またはデバッグを終了してください。", "Finish running or debugging first."));
    if (!commitPanel()) return;
    convertSession++;
    convertReset();
    convertBusy(false);
    convertLabels();
    dialog.showModal();
  };
  dialog.onkeydown = e => e.stopPropagation();
  $("convertClose").onclick = () => dialog.close();
  $("convertLanguage").onchange = () => {
    convertReset();
    convertLabels();
  };
  $("convertExample").onclick = () => {
    if (composing) return;
    convertReset();
    $("convertSource").value = convertSamples[$("convertLanguage").value];
  };
  $("convertSource").oninput = convertReset;
  $("convertBrowse").onclick = () => $("convertFile").click();
  $("convertFile").onchange = event => {
    const file = event.target.files[0];
    event.target.value = "";
    if (file) convertTask("file", file);
  };
  $("convertImport").onclick = () => convertTask("import");
  $("convertExport").onclick = () => convertTask("export");
  $("convertDownload").onclick = convertDownload;
}

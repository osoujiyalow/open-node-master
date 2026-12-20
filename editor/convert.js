"use strict";

const convertMaxBytes = 65536;
const convertSamples = {
  arithmetic: {
    label: ["四則演算", "Arithmetic"],
    python: "def calculate(x: float) -> float:\n    return x * 2.0 + 2.0\n",
    rust: "fn calculate(x: f64) -> f64 { x * 2.0 + 2.0 }\n",
  },
  for: {
    label: ["回数指定ループ", "For loop"],
    python: "total = 0.0\nfor i in range(5):\n    total += 2.0\nprint(total)\n",
    rust: "fn main() {\n    let mut total: f64 = 0.0;\n    for i in 0..5 { total += 2.0; }\n    println!(\"{}\", total);\n}\n",
  },
  while: {
    label: ["条件ループ", "While loop"],
    python: "total = 0.0\nwhile total < 10.0:\n    total += 2.0\nprint(total)\n",
    rust: "fn main() {\n    let mut total: f64 = 0.0;\n    while total < 10.0 { total += 2.0; }\n    println!(\"{}\", total);\n}\n",
  },
  case: {
    label: ["文字列分岐・数値", "Case · number"],
    python: "def calculate(key: str) -> float:\n    if key == \"開始\":\n        return 1.0\n    elif key == \"停止\":\n        return 2.0\n    else:\n        return 0.0\n",
    rust: "fn calculate(key: &str) -> f64 {\n    match key {\n        \"開始\" => 1.0,\n        \"停止\" => 2.0,\n        _ => 0.0,\n    }\n}\n",
  },
  bool: {
    label: ["文字列分岐・真偽", "Case · Boolean"],
    python: "def running(key: str) -> bool:\n    if key == \"開始\":\n        return True\n    else:\n        return False\n",
    rust: "fn running(key: &str) -> bool {\n    match key {\n        \"開始\" => true,\n        _ => false,\n    }\n}\n",
  },
  caseText: {
    label: ["文字列分岐・文字列", "Case · text"],
    python: "def label(key: str) -> str:\n    if key == \"開始\":\n        return \"start\"\n    else:\n        return \"idle\"\n",
    rust: "fn label(key: &str) -> &str {\n    match key {\n        \"開始\" => \"start\",\n        _ => \"idle\",\n    }\n}\n",
  },
  array: {
    label: ["数値配列", "Numeric array"],
    python: "def calculate() -> list[float]:\n    return [1.0, 2.0]\n",
    rust: "fn calculate() -> [f64; 2] { [1.0, 2.0] }\n",
  },
  size: {
    label: ["配列サイズ", "Array size"],
    python: "def count() -> int:\n    return len([1.0, 2.0])\n",
    rust: "fn count() -> usize { [1.0, 2.0].len() }\n",
  },
  sum: {
    label: ["配列の合計", "Array sum"],
    python: "def measure() -> float:\n    return sum([1.0, 2.5, 3.0])\n",
    rust: "fn measure() -> f64 { [1.0, 2.5, 3.0].iter().sum::<f64>() }\n",
  },
  text: {
    label: ["文字列", "Text"],
    python: "def label() -> str:\n    return \"測定😀\"\n",
    rust: "fn label() -> String { String::from(\"測定😀\") }\n",
  },
  concat: {
    label: ["文字列連結", "Concatenate text"],
    python: "def join() -> str:\n    return \"測\" + \"定\"\n",
    rust: "fn join() -> String { String::from(\"測\") + \"定\" }\n",
  },
  length: {
    label: ["文字数", "Unicode length"],
    python: "def chars() -> int:\n    return len(\"測定😀\")\n",
    rust: "fn chars() -> usize { \"測定😀\".chars().count() }\n",
  },
  bytes: {
    label: ["UTF-8 バイト数", "UTF-8 byte length"],
    python: "def byte_count() -> int:\n    return len(\"測定😀\".encode(\"utf-8\"))\n",
    rust: "fn byte_count() -> usize { \"測定😀\".len() }\n",
  },
  multi: {
    label: ["複数関数・複数出力", "Functions & tuples"],
    python: "def scale(x: float) -> tuple[float, float]:\n    return x * 2.0, x + 1.0\n\ndef measure(x: float) -> float:\n    a, b = scale(x)\n    return a + b\n",
    rust: "fn scale(x: f64) -> (f64, f64) {\n    (x * 2.0, x + 1.0)\n}\n\nfn measure(x: f64) -> f64 {\n    let (a, b) = scale(x);\n    a + b\n}\n",
  },
};

function selectedConvertSample() {
  return convertSamples[$("convertSample").value][$("convertLanguage").value];
}

function convertReset() {
  $("convertStatus").textContent = "";
  $("convertError").textContent = "";
  $("convertManifest").textContent = "";
  $("convertReport").hidden = true;
  $("convertOutput").value = "";
  $("convertDownload").disabled = true;
}

function convertBusy(busy) {
  for (const key of ["Language", "Sample", "Source", "Browse", "File", "Example", "Import", "Export"])
    $("convert" + key).disabled = busy;
  $("convertDialog").setAttribute("aria-busy", String(busy));
}

function convertLabels() {
  const language = $("convertLanguage").selectedOptions[0].textContent;
  $("convertProject").textContent = t("対象 · ", "Project · ") + name + ".onm";
  $("convertImport").textContent = language + " → ONM  " + t("取り込み", "Import");
  $("convertExport").textContent = "ONM → " + language + "  " + t("書き出し", "Export");
  $("convertSource").placeholder = selectedConvertSample();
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
    ["Intro", "演算、反復、分岐、配列、文字列、複数関数の対応例を選ぶか、コードを貼り付けてください（UTF-8、上限 64 KiB）。取り込みは現在のプロジェクトを置き換え、書き出しは現在のプロジェクトからコードを生成します。変換時にコードは実行しません。",
      "Choose a supported example or paste UTF-8 code (64 KiB max). Examples cover arithmetic, loops, cases, arrays, text and multiple functions. Import replaces the project. Export uses the current project. Neither runs the code."],
    ["LanguageLabel", "言語", "Language"],
    ["SourceLabel", "入力コード", "Source input"],
    ["OutputLabel", "生成コード", "Generated source"],
    ["Example", "例を入力", "Use example"],
    ["Browse", "ファイルを開く", "Open file"],
    ["ManifestLabel", "変換記録", "Conversion manifest"],
  ]) $("convert" + key).textContent = t(ja, english);
  const selector = $("convertSample");
  const previous = selector.value || "arithmetic";
  selector.replaceChildren();
  for (const [id, sample] of Object.entries(convertSamples))
    selector.add(new Option(t(...sample.label), id));
  selector.value = previous;
  selector.setAttribute("aria-label", t("変換例", "Conversion example"));
  selector.onchange = convertLabels;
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
    $("convertSource").value = selectedConvertSample();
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

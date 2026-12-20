"use strict";

// Keep registration in this page only. An opened project never grants access.
const pluginCatalog = new Map();
let pluginPreview = null;
let pluginSession = 0;

function resetPlugins() {
  pluginSession++;
  pluginPreview = null;
  for (const record of pluginCatalog.values()) record.enabled = false;
}

function pluginNotice(message = "", error = false) {
  $("pluginError").textContent = error ? message : "";
  $("pluginStatus").textContent = error ? "" : message;
}

function pluginDescribe(parent, info) {
  const pkg = info.package;
  const heading = el(parent, "div", undefined, "plugin-heading");
  el(heading, "b", t(pkg.ja, pkg.en));
  el(parent, "small", pkg.id + " @" + pkg.version + " · " + pkg.permissions.join(", "));
  const types = list => list.length ? list.join(", ") : "∅";
  el(parent, "div", types(info.signature.inputs) + " → " + types(info.signature.outputs), "plugin-signature");
  return heading;
}

function pluginShowPreview(info) {
  pluginPreview = info;
  const panel = $("pluginPreview");
  panel.replaceChildren();
  $("pluginDownload").disabled = $("pluginRegister").disabled = !info;
  if (!info) {
    el(panel, "small", t("ファイル、サンプル、または作成した部品をここで確認します。",
      "Inspect a file, sample or package you create here."));
    return;
  }
  pluginDescribe(panel, info);
  const pkg = info.package;
  el(panel, "small", t("入口", "Entry") + " · " + pkg.entry.id + " @" + pkg.entry.version
    + " · " + pkg.project.subgraphs.length + t(" 定義", " definitions"));
}

function pluginList() {
  const list = $("pluginCatalog");
  list.replaceChildren();
  if (!pluginCatalog.size)
    el(list, "p", t("登録はまだありません。サンプルを確認してから登録できます。",
      "No packages yet. Inspect the sample, then register it."));
  for (const [key, record] of pluginCatalog) {
    const pkg = record.info.package;
    const card = el(list, "article", undefined, "plugin-card");
    card.dataset.plugin = pkg.id;
    card.dataset.version = pkg.version;
    const heading = pluginDescribe(card, record.info);
    el(heading, "small", record.enabled ? t("有効", "Enabled") : t("無効", "Disabled"),
      record.enabled ? "plugin-enabled" : "");
    const label = el(card, "label", t("入力値の配列（JSON）", "Input values (JSON array)"));
    const args = el(label, "input", undefined, "plugin-args");
    args.value = record.args;
    args.spellcheck = false;
    args.oninput = () => { record.args = args.value; };
    const actions = el(card, "div", undefined, "plugin-row");
    const toggle = button(actions, record.enabled ? t("無効化", "Disable") : t("有効化", "Enable"), () => {
      const enable = !record.enabled;
      for (const entry of pluginCatalog.values())
        if (entry.info.package.id === pkg.id) entry.enabled = false;
      record.enabled = enable;
      pluginList();
      pluginNotice(pkg.id + " @" + pkg.version + " · " +
        (enable ? t("このプロジェクトで有効", "Enabled for this project") : t("無効", "Disabled")));
    }, "plugin-toggle");
    toggle.setAttribute("aria-pressed", String(record.enabled));
    const insert = button(actions, t("挿入", "Insert"), () => pluginInsert(record), "plugin-insert");
    insert.disabled = !record.enabled;
    button(actions, t("登録解除", "Remove"), () => {
      pluginCatalog.delete(key);
      pluginList();
      pluginNotice(t("登録を解除しました。挿入済みのノードは残ります。",
        "Removed from the catalog. Embedded nodes remain in the project."));
    }, "plugin-remove");
  }
}

// The dialog can be closed while a detached worker is validating a package.
async function pluginTask(prepare) {
  const dialog = $("pluginsDialog");
  if (composing || dialog.getAttribute("aria-busy") === "true") return;
  const session = ++pluginSession;
  const active = () => session === pluginSession && dialog.open;
  dialog.setAttribute("aria-busy", "true");
  dialog.querySelector(".plugin-columns").inert = true;
  pluginNotice(t("検査中…", "Checking…"));
  try {
    const finish = await prepare();
    if (active()) finish();
  } catch (e) {
    if (active()) pluginNotice(e.message || String(e), true);
  } finally {
    if (session === pluginSession) {
      dialog.setAttribute("aria-busy", "false");
      dialog.querySelector(".plugin-columns").inert = false;
    }
  }
}

function pluginInspect(file) {
  pluginTask(async () => {
    pluginShowPreview(null);
    let text = pluginSample;
    if (file) {
      if (!/\.onmp$/i.test(file.name)) throw Error(t(".onmp を選択してください。", "Choose an .onmp file."));
      if (file.size > 1048576) throw Error("> 1 MiB");
      const bytes = await file.arrayBuffer();
      try {
        text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
      } catch {
        throw Error(t("UTF-8 形式が必要です。", "Expected UTF-8."));
      }
    }
    // Give unparsed text to the strict decoder so duplicate keys stay visible.
    const data = await pluginRequest("inspect", { text });
    return () => {
      pluginShowPreview(data);
      pluginNotice(t("検査完了。登録前に ID、版、入出力を確認してください。",
        "Checked. Review the ID, version and ports before registering."));
    };
  });
}

function pluginPack() {
  pluginTask(async () => {
    pluginShowPreview(null);
    const entry = defs()[$("pluginDefinition").selectedIndex];
    const id = $("pluginId").value.trim(), version = $("pluginVersion").valueAsNumber;
    const ja = $("pluginJa").value.trim(), en = $("pluginEn").value.trim();
    if (!/^[a-z0-9._-]{1,64}$/.test(id))
      throw Error(t("ID は半角英小文字、数字、. _ - の1～64文字です。",
        "Use 1–64 lowercase ASCII letters, digits, dots, underscores or hyphens for the ID."));
    if (!Number.isInteger(version) || version < 1 || version > 4294967295)
      throw Error(t("版は 1〜4294967295 の整数です。", "Version must be an integer from 1 to 4294967295."));
    if (!ja || !en) throw Error(t("日英の名前を入力してください。", "Enter names in both languages."));
    const data = await pluginRequest("pack", { project: clone(project), entry: ref(entry), id, version, ja, en });
    return () => {
      pluginShowPreview(data);
      pluginNotice(t("部品を作成しました。ダウンロードまたは登録できます。",
        "Package ready to download or register."));
    };
  });
}

function pluginRegister() {
  if (!pluginPreview) return;
  const { id, version } = pluginPreview.package;
  const key = str([id, version]);
  if (pluginCatalog.has(key))
    return pluginNotice(t("この ID と版は登録済みです。", "This ID and version are already registered."), true);
  const inputs = pluginPreview.signature.inputs.map(type => {
    if (type === "number") return id === "lab.gain" ? 20 : 0;
    if (type === "bool") return false;
    if (type === "array") return [];
    return "";
  });
  pluginCatalog.set(key, { info: pluginPreview, enabled: false, args: str(inputs) });
  pluginList();
  pluginNotice(t("無効状態で登録しました。挿入するには有効化してください。",
    "Registered as disabled. Enable the package to insert it."));
}

function pluginInsert(record) {
  if (!record.enabled) return;
  pluginTask(async () => {
    let args;
    try {
      args = parse(record.args);
      if (!Array.isArray(args)) throw Error();
    } catch {
      throw Error(t("入力値を JSON 配列で指定してください。", "Enter inputs as a JSON array."));
    }
    const owner = project, before = str(owner);
    const data = await pluginRequest("insert", {
      project: clone(owner), package: record.info.package, args, allow: true,
    });
    return () => {
      if (owner !== project || before !== str(project) || !record.enabled || composing)
        throw Error(t("プロジェクトまたは権限が変わりました。", "Project or permission changed."));
      const known = new Set(owner.graph.nodes.map(n => n.id));
      const call = data.project.graph.nodes.find(n => !known.has(n.id) && op(n) === "call");
      if (!call) throw Error(t("呼出ノードがありません。", "Missing call node."));
      change(() => {
        project = data.project;
        resetFrames();
        scope = 0;
        selected = new Set([call.id]);
      });
      fit();
      pluginDefinitions();
      pluginNotice(t("メインに挿入しました。未実行です。", "Inserted in Main without running.") + " · " + call.id);
    };
  });
}

function pluginDefinitions() {
  const select = $("pluginDefinition");
  options(select, defs().map(d => d.id + " @" + d.version), scope ? scope - 1 : 0);
  const empty = !defs().length;
  if (empty) select.add(new Option(t("サブグラフなし", "No subgraphs"), ""));
  for (const field of $("pluginBuilder").querySelectorAll("input, select, button"))
    field.disabled = empty;
  function suggest() {
    const entry = defs()[select.selectedIndex];
    const stem = entry?.id.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
    $("pluginId").value = entry ? "local." + (stem || "part" + (select.selectedIndex + 1)).slice(0, 58) : "";
    $("pluginVersion").value = entry?.version || 1;
    $("pluginJa").value = $("pluginEn").value = entry?.id || "";
  }
  suggest();
  select.onchange = suggest;
}

function renderPlugins() {
  const dialog = $("pluginsDialog");
  const language = t("ja", "en");
  if (dialog.lang === language) return;
  dialog.lang = language;
  for (const [id, ja, en] of [
    ["pluginsOpen", "拡張", "Plugins"],
    ["pluginsTitle", "拡張部品", "Plugins"],
    ["pluginsIntro", "純粋な計算グラフの部品（.onmp、上限 1 MiB）を検査・登録します。登録時や挿入時には実行しません。",
      "Inspect and register pure graph packages (.onmp, up to 1 MiB). Registration and insertion do not run the graph."],
    ["pluginBrowse", "ファイルを開く", "Open package"],
    ["pluginSample", "サンプルを確認", "Inspect sample"],
    ["pluginBuildTitle", "サブグラフから作成", "Package a subgraph"],
    ["pluginDefinitionLabel", "サブグラフ", "Subgraph"],
    ["pluginIdLabel", "部品 ID", "Package ID"],
    ["pluginVersionLabel", "版", "Version"],
    ["pluginJaLabel", "名前（日本語）", "Japanese name"],
    ["pluginEnLabel", "名前（英語）", "English name"],
    ["pluginCreate", "部品を作成", "Create package"],
    ["pluginPreviewTitle", "検査結果", "Inspection"],
    ["pluginDownload", "保存 .onmp", "Download .onmp"],
    ["pluginRegister", "登録", "Register"],
    ["pluginCatalogTitle", "このページの登録一覧", "Session catalog"],
    ["pluginScope", "登録はページを閉じると消えます。プロジェクトを開くと全件無効になります。同一 ID の有効な版は1つだけです。無効化や登録解除後も挿入済みのノードは使えます。",
      "Registration lasts until reload or close. Opening a project disables all entries. Enable one version per ID. Embedded nodes keep working after disabling or removing a package."],
  ]) $(id).textContent = t(ja, en);
  $("pluginsClose").setAttribute("aria-label", t("閉じる", "Close"));
  $("pluginsOpen").onclick = () => {
    if (composing) return;
    if (job || dbg.worker) return fail(t("実行またはデバッグを終了してください。", "Finish running or debugging first."));
    if (!commitPanel()) return;
    pluginSession++;
    dialog.setAttribute("aria-busy", "false");
    dialog.querySelector(".plugin-columns").inert = false;
    pluginNotice();
    pluginDefinitions();
    pluginShowPreview(pluginPreview);
    pluginList();
    dialog.showModal();
  };
  dialog.onkeydown = e => e.stopPropagation();
  $("pluginsClose").onclick = () => dialog.close();
  $("pluginBrowse").onclick = () => $("pluginFile").click();
  $("pluginFile").onchange = event => {
    const file = event.target.files[0];
    event.target.value = "";
    if (file) pluginInspect(file);
  };
  $("pluginSample").onclick = () => pluginInspect();
  $("pluginCreate").onclick = pluginPack;
  $("pluginRegister").onclick = pluginRegister;
  $("pluginDownload").onclick = () => {
    if (!pluginPreview) return;
    const pkg = pluginPreview.package;
    downloadBytes(new TextEncoder().encode(str(pkg)), pkg.id + "-v" + pkg.version + ".onmp");
  };
}

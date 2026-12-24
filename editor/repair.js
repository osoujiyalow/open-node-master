// IDE-007. Prepare a detached candidate. Keep callers and versions unchanged:
// filling a missing definition repairs every exact reference to that version.
async function prepareRepair(p, target, file, signal) {
  signal?.throwIfAborted();
  const updated = structuredClone(p);
  const root = ref(target);
  const key = libraryKey(root);
  const definitions = updated.subgraphs ?? [];
  const existing = libraryIndex(definitions);
  const references = owner => owner.graph.nodes.some(({op}) =>
    graphTargets(op).some(candidate => same(candidate, root)));
  if (existing.has(key) || !(references(updated) || definitions.some(references)))
    throw Error(t("未解決の参照を選んでください。", "Select an unresolved reference.") + " · " + key);
  if (!file || !/\.onm$/i.test(file.name) || file.size > 8388608)
    throw Error(t("8 MiB 以下の .onm を選んでください。", "Choose an .onm file up to 8 MiB."));

  const bytes = await file.arrayBuffer();
  const {project: source, issue} = await requestDocument(bytes, undefined, signal);
  signal?.throwIfAborted();
  if (issue) throw Error(issue);
  if (source.graph.nodes.length || !source.subgraphs?.length)
    throw Error(t("メインが空で定義を含む .onm を選んでください。",
      "Choose an .onm with an empty main and at least one definition."));

  const required = libraryClosure(source, root);
  checkReplacementNumbers(required);
  const additions = required.filter(d => !existing.has(libraryKey(d)));
  const inspect = doc => requestDocument(new TextEncoder().encode(str(doc)).buffer, undefined, signal);
  if (additions.length !== required.length) {
    // The local draft is unresolved by design. Use its canonical definitions
    // for equality and require a clean validation of the final merge below.
    const canonical = libraryIndex((await inspect(updated)).project.subgraphs);
    for (const d of required) {
      const local = canonical.get(libraryKey(d));
      if (local && str(local) !== str(d))
        throw Error(t("同じ ID・版に異なる定義があります",
          "Conflicting definition at the same ID and version") + " · " + libraryKey(d));
    }
  }

  updated.subgraphs = definitions.concat(additions);
  const imported = libraryLayout(source, additions);
  checkReplacementNumbers(imported);
  updated.layout ??= {};
  for (const [field, entries] of Object.entries(imported))
    updated.layout[field] = {...entries, ...updated.layout[field]};
  const merged = await inspect(updated);
  signal?.throwIfAborted();
  if (merged.issue) throw Error(merged.issue);
  return {updated, additions};
}

function showRepair(dialog,owner,target) {
  const panel = el(dialog, "section");
  panel.id = "repairPanel";
  el(panel, "h3", t("修復対象", "Repair") + " · " + target.id + " @" + target.version);
  const file = el(el(panel,"label",t("定義ライブラリを選択", "Choose a definition library")), "input");
  file.type = "file";
  file.id = "repairFile";
  file.accept = ".onm";
  const status = el(panel,"p");
  status.setAttribute("role","status");
  const error = el(panel,"div");
  error.id = "repairError";
  error.setAttribute("role","alert");
  const apply = button(panel,t("定義を追加して修復","Add definitions and repair"),commit,"primary");
  apply.id = "repairApply";
  apply.disabled = true;
  let request, candidate, before;
  const stale = () => owner !== project || before !== str(owner) || !dialog.open || !panel.isConnected;
  const retry = () => t("文書が変わりました。候補を選び直してください。","Document changed. Choose a candidate again.");
  file.onchange = async () => {
    request?.abort();
    const current = request = new AbortController();
    candidate = null;
    apply.disabled = true;
    error.textContent = status.textContent = "";
    const source = file.files[0];
    if (!source) return;
    before = str(owner);
    status.textContent = t("ID・版・配線と端子の型を検証中…","Checking ID, version, wiring and port types…");
    try {
      const next = await prepareRepair(owner,target,source,current.signal);
      if (current.signal.aborted) return;
      if (stale()) throw Error(retry());
      candidate = next;
      status.textContent = t("追加する定義 ", "Definitions to add · ") +
        next.additions.map(d => d.id + " @" + d.version).join(", ");
      apply.disabled = false;
    } catch (e) {
      if (current.signal.aborted) return;
      status.textContent = "";
      error.textContent = e.message;
    }
  };
  function commit() {
    if (!candidate || composing || job || dbg.worker) return;
    if (stale()) {
      error.textContent = retry();
      apply.disabled = true;
      return;
    }
    change(() => {
      project.subgraphs = project.subgraphs.concat(candidate.additions);
      project.layout = candidate.updated.layout;
    });
    dialog.close();
  }
  file.focus();
  return () => { request?.abort(); panel.remove(); };
}

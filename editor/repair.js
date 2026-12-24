// IDE-007. Prepare a detached candidate. Keep callers and versions unchanged:
// filling a missing definition repairs every exact reference to that version.
async function prepareRepair(p, target, files, signal) {
  signal?.throwIfAborted();
  const updated = structuredClone(p);
  const root = ref(target);
  const key = libraryKey(root);
  const definitions = updated.subgraphs ?? [];
  const existing = libraryIndex(definitions);
  const missing = new Map();
  for (const owner of [updated, ...definitions]) {
    for (const {op} of owner.graph.nodes) {
      for (const candidate of graphTargets(op)) {
        const id = libraryKey(candidate);
        if (!existing.has(id)) missing.set(id, candidate);
      }
    }
  }
  if (!missing.has(key))
    throw Error(t("未解決の参照を選んでください。", "Select an unresolved reference.") + " · " + key);
  if (!files.length || files.some(file => !/\.onm$/i.test(file.name)))
    throw Error(t(".onm を選んでください。", "Choose .onm files."));

  const libraries = await readReplacementFiles(files, signal);
  const incoming = new Map(), sources = new Map(), conflicts = new Set();
  for (const {name, project: source, issue} of libraries) {
    if (issue) throw Error(name + " · " + issue);
    if (source.graph.nodes.length || !source.subgraphs?.length)
      throw Error(name + " · " + t("メインが空で定義を含む .onm を選んでください。",
        "Choose an .onm with an empty main and at least one definition."));
    for (const [id, d] of libraryIndex(source.subgraphs)) {
      if (!incoming.has(id)) {
        incoming.set(id, d);
        sources.set(id, source);
      } else if (str(incoming.get(id)) !== str(d)) {
        conflicts.add(id);
      }
    }
  }

  // Resolve every missing root in the draft, including references in unused
  // definitions. Ignore unrelated candidates, even if their versions differ.
  const required = libraryDependencies({subgraphs: [...incoming.values()]}, missing.values());
  const conflict = id => Error(t("同じ ID・版に異なる定義があります",
    "Conflicting definition at the same ID and version") + " · " + id);
  for (const d of required) {
    const id = libraryKey(d);
    if (conflicts.has(id)) throw conflict(id);
  }
  const additions = required.filter(d => !existing.has(libraryKey(d)));
  const inspect = doc => requestDocument(new TextEncoder().encode(str(doc)).buffer, undefined, signal);
  if (additions.length !== required.length) {
    // The local draft is unresolved by design. Use its canonical definitions
    // for equality and require a clean validation of the final merge below.
    const canonical = libraryIndex((await inspect(updated)).project.subgraphs);
    for (const d of required) {
      const local = canonical.get(libraryKey(d));
      if (local && str(local) !== str(d)) throw conflict(libraryKey(d));
    }
  }

  updated.subgraphs = definitions.concat(additions);
  updated.layout ??= {};
  // Identical copies use the first candidate's layout. Local edits win.
  for (const {project: source} of libraries) {
    const added = additions.filter(d => sources.get(libraryKey(d)) === source);
    for (const [field, entries] of Object.entries(libraryLayout(source, added)))
      updated.layout[field] = {...entries, ...updated.layout[field]};
  }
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
  file.multiple = true;
  el(panel, "p", t("すべての欠落を補うライブラリをまとめて指定してください。最大16件、各8 MiB、合計16 MiBです。",
    "Choose libraries covering all missing references. Up to 16 files, 8 MiB each and 16 MiB total."));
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
    const source = Array.from(file.files);
    if (!source.length) return;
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
    if (!candidate || composing) return;
    if (job || dbg.worker) {
      error.textContent = t("実行が終わってから修復してください。", "Wait for execution to finish before applying.");
      return;
    }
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

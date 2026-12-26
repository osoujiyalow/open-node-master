// A library is an ordinary .onm with an empty main graph. It has no link to
// its source file. Keys match layoutKey(), including the exact version.
function libraryKey(d) {
  return str(ref(d));
}

function libraryIndex(definitions) {
  const index = new Map();
  for (const d of definitions) {
    const key = libraryKey(d);
    if (index.has(key))
      throw Error(t("定義の重複", "Duplicate definition") + " · " + key);
    index.set(key, d);
  }
  return index;
}

function libraryClosure(p, root) {
  return libraryDependencies(p, [root]);
}

function libraryDependencies(p, roots) {
  const index = libraryIndex(p.subgraphs),
    needed = new Map();
  function include(target) {
    const key = libraryKey(target);
    if (needed.has(key)) return;
    const d = index.get(key);
    if (!d)
      throw Error(t("参照先がありません", "Missing definition") + " · " + key);
    needed.set(key, d);
  }
  for (const root of roots) include(root);
  // Map iteration visits newly added entries once, even for shared dependencies.
  // The Rust validator diagnoses recursive calls before any download.
  for (const d of needed.values()) {
    for (const { op } of d.graph.nodes) {
      for (const target of graphTargets(op)) include(target);
    }
  }
  return [...needed.values()];
}

function libraryLayout(p, definitions) {
  const keys = definitions.map(libraryKey);
  const layout = {};
  for (const field of ["onm3", "annotations", "wireRoutes"]) {
    const saved = p.layout?.[field];
    if (!saved) continue;
    const entries = {};
    for (const key of keys)
      if (Object.hasOwn(saved, key)) entries[key] = saved[key];
    if (Object.keys(entries).length) layout[field] = entries;
  }
  return layout;
}

// File reads and validation yield to the UI. Work on a detached copy and
// check both replacements (including undo) and in-place edits before commit.
async function libraryOperation(prepare) {
  if (composing || drag) return false;
  const owner = project,
    originalName = name,
    before = str(owner);
  try {
    const commit = await prepare(JSON.parse(before));
    if (project !== owner) return false;
    if (composing || drag || name !== originalName || str(project) !== before)
      throw Error(
        t(
          "編集中のため中止しました。再試行してください。",
          "Project changed. Please retry.",
        ),
      );
    commit();
    return true;
  } catch (e) {
    if (project === owner) fail(e.message || String(e));
    return false;
  }
}

async function exportLibrary(d) {
  if (!d) return false;
  return libraryOperation(async (p) => {
    const subgraphs = libraryClosure(p, d),
      root = subgraphs[0];
    const draft = await encodeProject({
      schema_version: 2,
      graph: { nodes: [] },
      subgraphs,
      layout: libraryLayout(p, subgraphs),
    });
    if (draft.issue) throw Error(draft.issue);
    const stem = /^[\p{L}\p{N}_-]{1,48}$/u.test(root.id)
      ? "subgraph-" + root.id
      : "subgraph";
    return () => {
      downloadBytes(draft.bytes, stem + "-v" + root.version + ".onm");
      notifyProject(
        t("書き出した定義数", "Definitions exported") +
          " · " +
          subgraphs.length,
      );
    };
  });
}

async function importLibrary(file) {
  if (!file) return false;
  return libraryOperation(async (p) => {
    if (file.size > 8 * 1024 * 1024) throw Error("> 8 MiB");
    const { project: source, issue } = await readProjectBytes(
      await file.arrayBuffer(),
    );
    if (issue) throw Error(issue);
    if (source.graph.nodes.length || !source.subgraphs.length)
      throw Error(
        t(
          "メインが空で定義を含む .onm を選んでください。",
          "Choose an .onm with an empty main and at least one definition.",
        ),
      );

    const incoming = libraryIndex(source.subgraphs);
    // Newly authored nodes may omit default fields. Compare the codec's
    // canonical definitions, not the editor's object property insertion order.
    const overlap = p.subgraphs.some((d) => incoming.has(libraryKey(d)));
    const existing = overlap
      ? libraryIndex((await encodeProject(p)).project.subgraphs)
      : new Map();
    const additions = [];
    for (const [key, d] of incoming) {
      const local = existing.get(key);
      if (!local) additions.push(d);
      else if (str(local) !== str(d))
        throw Error(
          t(
            "同じ ID・版に異なる定義があります",
            "Conflicting definition at the same ID and version",
          ) +
            " · " +
            key,
        );
    }

    // Keep local layout for reused definitions. Import no main layout,
    // unrelated graph metadata or project-level preferences.
    if (additions.length) {
      p.subgraphs = p.subgraphs.concat(additions);
      for (const [field, entries] of Object.entries(libraryLayout(source, additions)))
        p.layout[field] = { ...p.layout[field], ...entries };
      const merged = await encodeProject(p);
      if (merged.issue) throw Error(merged.issue);
    }
    return () => {
      if (additions.length)
        change(() => {
          project.subgraphs = defs().concat(additions);
          project.layout = p.layout;
        });
      notifyProject(
        t("追加", "Added") +
          " " +
          additions.length +
          " · " +
          t("再利用", "Reused") +
          " " +
          (incoming.size - additions.length),
      );
    };
  });
}

// Adding one leaf increases the depth of every path reaching this scope.
// Reuse neither a dangling reference nor a layout of a missing definition.
function leafIdFactory(owner = current()) {
  const names = new Set(defs().map(d => d.id)), callers = new Map();
  for (const graph of [project, ...defs()]) {
    for (const n of graph.graph.nodes) {
      for (const target of graphTargets(n.op)) {
        names.add(target.id);
        if (owner === project || graph === project) continue;
        const callee = libraryKey(target);
        if (!callers.has(callee)) callers.set(callee, new Set());
        callers.get(callee).add(libraryKey(graph));
      }
    }
  }
  // Include all caller paths of a shared definition. Each new leaf adds one level.
  let level = new Set(owner === project ? [] : [libraryKey(owner)]);
  for (let depth = 2; level.size; depth++) {
    if (depth > 32)
      throw Error(t("サブグラフの循環または32段を超える入れ子です。",
        "A subgraph cycle or nesting beyond 32 levels was detected."));
    const parents = new Set();
    for (const id of level)
      for (const caller of callers.get(id) || []) parents.add(caller);
    level = parents;
  }
  return prefix => {
    for (let i = 1; ; i++) {
      const id = prefix + i, key = libraryKey({id, version:1});
      if (names.has(id) || ["onm3","wireRoutes","annotations","loopPositions"].some(field =>
        Object.hasOwn(project.layout[field] || {}, key))) continue;
      names.add(id);
      return id;
    }
  };
}

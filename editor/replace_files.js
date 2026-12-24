// IDE-008. Read and validate detached projects only. Never invoke Run,
// replace the active project, or initiate downloads in this layer.
function replacementNameKey(name) {
  if (typeof name !== "string" || !name.trim() || /[\\/\0]/.test(name))
    throw Error(t("ファイル名を確認してください。", "Check the file name."));
  return name.normalize("NFC").toLowerCase();
}

// Rust accepts exact JSON integers outside Number's safe range. A file
// edited via JSON.parse would otherwise silently change unrelated fields.
// Typed integer literals are decimal strings and retain their full range.
function checkReplacementNumbers(value) {
  if (typeof value === "number") {
    if (!Number.isFinite(value) || (Number.isInteger(value) && !Number.isSafeInteger(value)))
      throw Error(t("精度を保証できない数値が含まれています。",
        "This file contains a number that cannot be safely round-tripped."));
  } else if (Array.isArray(value)) {
    for (const item of value) checkReplacementNumbers(item);
  } else if (value && typeof value === "object") {
    for (const key in value)
      if (Object.hasOwn(value, key)) checkReplacementNumbers(value[key]);
  }
}

async function readReplacementFiles(files, signal) {
  signal?.throwIfAborted();
  if (files.length > 16)
    throw Error(t("追加できるファイルは16件までです。", "Select up to 16 additional files."));
  const names = new Set();
  let total = 0;
  for (const file of files) {
    const key = replacementNameKey(file.name);
    if (names.has(key))
      throw Error(t("ファイル名が重複しています。", "Duplicate file name.") + " · " + file.name);
    names.add(key);
    total += file.size;
    if (file.size > 8388608 || total > 16777216)
      throw Error(t("各ファイルは8 MiB、合計16 MiBまでです。",
        "Each file is limited to 8 MiB and the total to 16 MiB."));
  }
  const results = [];
  for (const file of files) {
    try {
      signal?.throwIfAborted();
      const bytes = await file.arrayBuffer();
      signal?.throwIfAborted();
      const {project, issue} = await requestDocument(bytes, undefined, signal);
      signal?.throwIfAborted();
      checkReplacementNumbers(project);
      results.push({name:file.name, project, issue});
    } catch (error) {
      signal?.throwIfAborted();
      throw Error(file.name + " · " + error.message);
    }
  }
  return results;
}

async function prepareReplacementCopies(updated, names, indices, signal) {
  signal?.throwIfAborted();
  if (updated.length !== names.length || updated.length > 17)
    throw Error(t("対象のファイル一覧を確認してください。", "Check the file list."));
  const reserved = new Set(names.map(replacementNameKey));
  const copies = [];
  for (const i of indices) {
    signal?.throwIfAborted();
    if (!Number.isInteger(i) || i < 1 || i >= updated.length)
      throw Error(t("追加ファイルを選び直してください。", "Reselect the additional files."));
    const name = names[i].replace(/\.(?:onm|json)$/i, "") + "-edited.onm";
    const key = replacementNameKey(name);
    if (reserved.has(key))
      throw Error(t("コピー名が重複しています。", "Conflicting copy name.") + " · " + name);
    reserved.add(key);
    try {
      checkReplacementNumbers(updated[i]);
      const input = new TextEncoder().encode(str(updated[i])).buffer;
      const {project, bytes, issue} = await requestDocument(input, undefined, signal);
      signal?.throwIfAborted();
      checkReplacementNumbers(project);
      copies.push({name, bytes, issue});
    } catch (error) {
      signal?.throwIfAborted();
      throw Error(names[i] + " · " + error.message);
    }
  }
  return copies;
}

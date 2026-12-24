// All incoming documents pass through the same strict Rust decoder, even
// browser recovery snapshots. Only the user's Run action may execute a graph.
function notifyProject(msg) {
  $("status").textContent = msg;
}
function downloadBytes(bytes, filename) {
  const link = document.createElement("a");
  link.download = filename;
  link.href = URL.createObjectURL(
    new Blob([bytes], { type: "application/json" }),
  );
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 5000);
}
function openProjectBuffer(buffer, fileName, restored = false) {
  if (buffer.byteLength > 8388608) return fail("> 8 MiB");
  if (replaceOK()) execute(false, buffer, fileName, false, restored);
}
$("file").onchange = async (e) => {
  const file = e.target.files[0];
  e.target.value = "";
  if (!file) return;
  if (file.size > 8388608) return fail("> 8 MiB");
  try {
    openProjectBuffer(
      await file.arrayBuffer(),
      file.name.replace(/\.onm$/i, ""),
    );
  } catch (error) {
    fail(error.message);
  }
};
$("libraryFile").onchange = (e) => {
  const file = e.target.files[0];
  e.target.value = "";
  if (file) importLibrary(file);
};

// A library operation validates a detached candidate. It must not cancel
// or replace the project that is currently being edited.
async function requestDocument(input, conversion, signal) {
  signal?.throwIfAborted();
  const limit = conversion?.conflicts ? 3 * 8388608 + 8 : conversion?.compare ? 2 * 8388608 + 4 : 8388608;
  if (input.byteLength > limit) throw Error("> 8 MiB");
  const worker = new Worker(workerUrl);
  let timer, cancel;
  try {
    const data = await new Promise((resolve, reject) => {
      cancel = () => reject(signal.reason);
      signal?.addEventListener("abort", cancel, { once: true });
      timer = setTimeout(() => reject(Error(t("時間切れ", "Timeout"))), 15000);
      worker.onerror = (e) => reject(Error(e.message));
      worker.onmessage = (e) => resolve(e.data);
      worker.postMessage({
        input,
        conversion,
        draft: !conversion,
        run: false,
        lang: t("ja", "en"),
      });
    });
    if (data.error) throw Error(data.error);
    if (conversion) return data;
    return {
      project: JSON.parse(data.document),
      bytes: new TextEncoder().encode(data.document),
      issue: data.issue,
    };
  } finally {
    signal?.removeEventListener("abort", cancel);
    clearTimeout(timer);
    worker.terminate();
  }
}
function encodeProject(p) {
  return readProjectBytes(new TextEncoder().encode(str(p)).buffer);
}

function readProjectBytes(input) {
  return requestDocument(input);
}
function convertCode(action, language, input) {
  const bytes = new TextEncoder().encode(action === "import" ? input : str(input));
  return requestDocument(bytes.buffer, { action, language });
}

function pluginRequest(action, payload) {
  return requestDocument(new TextEncoder().encode(str(payload)).buffer, { plugin: action });
}

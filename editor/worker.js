// Minimal WASI preview 1 host. No directories, environment variables or sockets.
self.onmessage = async ({ data: { input, lang, run, draft } }) => {
  try {
    const encode = (s) => new TextEncoder().encode(s);
    const args = [
      "onm",
      "--lang",
      lang,
      run ? "editor-run" : draft ? "editor-draft" : "editor-check",
    ].map((s) => encode(s + "\0"));
    const bytes = new Uint8Array(input),
      streams = [[], [], []];
    let offset = 0,
      memory;
    const view = () => new DataView(memory.buffer);
    const put = (p, v) => view().setUint32(p, v, true);
    const get = (p) => view().getUint32(p, true);
    function transfer(fd, p, len, out, read) {
      if (read ? fd !== 0 : ![1, 2].includes(fd)) return 8;
      let total = 0;
      for (let i = 0; i < len; i++, p += 8) {
        const buf = new Uint8Array(memory.buffer, get(p), get(p + 4));
        if (read) {
          const chunk = bytes.subarray(offset, offset + buf.length);
          buf.set(chunk);
          offset += chunk.length;
          total += chunk.length;
        } else {
          streams[fd].push(buf.slice());
          total += buf.length;
        }
      }
      put(out, total);
      return 0;
    }
    const bad = () => 8;
    const wasi = {
      args_sizes_get(a, b) {
        put(a, args.length);
        put(
          b,
          args.reduce((n, x) => n + x.length, 0),
        );
        return 0;
      },
      args_get(p, b) {
        for (const a of args) {
          put(p, b);
          p += 4;
          new Uint8Array(memory.buffer, b, a.length).set(a);
          b += a.length;
        }
        return 0;
      },
      environ_sizes_get(a, b) {
        put(a, 0);
        put(b, 0);
        return 0;
      },
      environ_get: () => 0,
      fd_read: (...a) => transfer(...a, true),
      fd_write: (...a) => transfer(...a, false),
      fd_close: bad,
      fd_fdstat_get: bad,
      fd_prestat_get: bad,
      fd_prestat_dir_name: bad,
      path_open: bad,
      clock_time_get(id, precision, p) {
        view().setBigUint64(
          p,
          BigInt(Math.round(performance.now() * 1e6)),
          true,
        );
        return 0;
      },
      proc_exit(code) {
        throw { code };
      },
    };
    const { instance } = await WebAssembly.instantiate(
      Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0)),
      { wasi_snapshot_preview1: wasi },
    );
    memory = instance.exports.memory;
    try {
      instance.exports._start();
    } catch (e) {
      if (e.code === undefined) throw e;
    }
    const error = await new Blob(streams[2]).text();
    postMessage(
      error ? { error } : JSON.parse(await new Blob(streams[1]).text()),
    );
  } catch (e) {
    postMessage({ error: String(e) });
  }
};

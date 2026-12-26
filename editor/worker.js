// JSPI suspends the active WASM stack inside fd_read. No replay or second
// evaluation is needed to inspect a value or to resume an invocation.
function debugTransport(config, memorySize) {
  const decoder = new TextDecoder();
  const key = (e) => JSON.stringify([e.graph?.id, e.graph?.version, e.id]);
  let breaks = new Map(config.breaks);
  let command = "into",
    depth = 0,
    targetFrame,
    ticket = 0,
    resolvePause;
  let pending = "",
    at,
    done,
    lastYield = performance.now();
  let calls = [], callsTruncated = false;
  // Track active invocations across progress messages. Equal depths can
  // represent different iterations or sibling calls.
  const parents = new Map();
  function inCurrentChain(id) {
    if (callsTruncated) return false;
    let current = at.frame;
    while (parents.has(current)) {
      if (current === id) return true;
      const parent = parents.get(current);
      if (parent === null || parent >= current) break;
      current = parent;
    }
    return false;
  }
  // Keep a bounded prefix across all progress and pause messages. Charge
  // compact UTF-8 JSON plus commas and reserve 64 extra bytes per event
  // for the replay view (unique edge, step index and up to 20 time digits).
  const transferEncoder = new TextEncoder();
  let transfers = [], transfersTruncated = false, transferCount = 0, transferBytes = 4096;
  let runningSince = lastYield, activeMs = 0;
  function recordTransfers(event) {
    if (transfersTruncated) return;
    const {sources, graph, id:target, frame} = event;
    const at_ns = Math.round((activeMs + (performance.now() - runningSince)) * 1e6);
    if (!Number.isSafeInteger(at_ns) || at_ns < 0 || !Array.isArray(sources) ||
        sources.length !== (event.input_count ?? event.inputs.length)) {
      transfersTruncated = true;
      return;
    }
    // Use every connected pin, including repeats, even if the inputs preview
    // was shortened. Neither order dependencies nor values enter this trace.
    for (const [index, source] of sources.entries()) {
      if (transferCount >= 50000) {
        transfersTruncated = true;
        break;
      }
      const entry = {at_ns, graph, source, target, index, frame};
      const bytes = transferEncoder.encode(JSON.stringify(entry)).byteLength + 1 + 64;
      if (transferBytes + bytes > 8388608) {
        transfersTruncated = true;
        break;
      }
      transfers.push(entry);
      transferBytes += bytes;
      transferCount++;
    }
  }
  let history = [], historyBytes = 0, historyDropped = false;
  let values = new Map(),
    reserved = 0;
  function chunk(bytes) {
    pending += decoder.decode(bytes, { stream: true });
    if (!pending.includes("\n")) return;
    const lines = pending.split("\n");
    pending = lines.pop();
    for (const line of lines) {
      if (!line.trim()) continue;
      const event = JSON.parse(line);
      if (event.kind === "call") {
        const {start, end} = event.event;
        if (start) parents.set(start.id, start.parent);
        if (end) parents.delete(end.id);
        calls.push(event.event);
        continue;
      }
      if (event.kind === "truncated") { callsTruncated = true; continue; }
      if (event.kind === "done") {
        done = event;
        continue;
      }
      reserved = event.reserved;
      if (event.kind === "before") {
        recordTransfers(event);
        delete event.sources;
        at = event;
      } else if (event.kind === "after") {
        const k = key(event);
        event.count = (values.get(k)?.count || 0) + 1;
        values.set(k, event);
        const bytes = transferEncoder.encode(line).byteLength;
        history.push({event, bytes});
        historyBytes += bytes;
        while (history.length > 1024 || historyBytes > 2097152) {
          historyBytes -= history.shift().bytes;
          historyDropped = true;
        }
      }
    }
  }
  function send(kind, extra = {}) {
    postMessage({
      kind,
      calls, callsTruncated,
      transfers, transfersTruncated,
      values: [...values.values()],
      history, historyDropped,
      at,
      reserved,
      memory: memorySize(),
      ...extra,
    });
    calls = [];
    transfers = [];
    values.clear();
    history = [];
    historyBytes = 0;
    historyDropped = false;
  }
  self.onmessage = ({ data }) => {
    if (data.breaks) breaks = new Map(data.breaks);
    if (data.command === "pause" && !resolvePause) command = "into";
    if (
      !resolvePause ||
      data.ticket !== ticket ||
      !["into", "over", "out", "continue", "outFrame"].includes(data.command) ||
      (data.command === "outFrame" && !inCurrentChain(data.frame))
    )
      return;
    command = data.command;
    targetFrame = data.frame;
    depth = at.depth;
    const resume = resolvePause;
    resolvePause = null;
    resume();
  };
  function hit(event) {
    const condition = breaks.get(key(event));
    if (condition === undefined) return false;
    if (condition === null) return true;
    const { index, operator, value } = condition;
    const input = event.inputs[index];
    if (typeof input !== typeof value) return null;
    switch (operator) {
      case "==":
        return input === value;
      case "!=":
        return input !== value;
      case ">=":
        return input >= value;
      case "<=":
        return input <= value;
      case ">":
        return input > value;
      case "<":
        return input < value;
      default:
        return null;
    }
  }
  async function wait() {
    if (!at) throw Error("Missing debug event");
    // Yield periodically so Pause and updated breakpoints reach a busy worker.
    if (performance.now() - lastYield > 32) {
      send("progress");
      await new Promise((resolve) => setTimeout(resolve, 0));
      lastYield = performance.now();
    }
    const match = hit(at);
    if (
      command === "into" ||
      (command === "over" && at.depth <= depth) ||
      (command === "out" && at.depth < depth) ||
      (command === "outFrame" && (callsTruncated || !parents.has(targetFrame))) ||
      match !== false
    ) {
      // Accumulate only running intervals, excluding time spent paused.
      activeMs += performance.now() - runningSince;
      await new Promise((resolve) => {
        resolvePause = resolve;
        send("paused", { ticket: ++ticket, conditionError: match === null });
      });
      runningSince = lastYield = performance.now();
    }
  }
  return {
    chunk,
    wait,
    finish(error) {
      if (error || !done) send("error", { error: error || "Missing result" });
      else send("complete", { result: done });
    },
  };
}
// Decode the bundled engine without invoking a callback for every byte.
function engineBytes() {
  if (typeof Uint8Array.fromBase64 === "function") return Uint8Array.fromBase64(WASM);
  const binary = atob(WASM);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < bytes.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

// Minimal WASI preview 1 host. No directories, environment variables or sockets.
self.onmessage = async ({ data: { input, lang, run, draft, debug, conversion, cooperative } }) => {
  const controlled = cooperative === true && run && !draft && !debug && !conversion;
  let cancelled = false, pauseRequested = false, ticket = 0, resolvePause;
  let pausedMs = 0;
  // Install the latches before the first await, including Wasm compilation.
  // Consume each ticket synchronously so an old resume cannot release a
  // subsequent pause. Cancellation wins and also wakes a suspended read.
  if (controlled) self.onmessage = ({ data }) => {
    if (data?.cancel === true) {
      cancelled = true;
      pauseRequested = false;
      resolvePause?.();
      resolvePause = undefined;
    } else if (data && Object.hasOwn(data, "resume")) {
      if (!resolvePause || data.resume !== ticket) {
        postMessage({invalidResume:true});
        return;
      }
      resolvePause();
      resolvePause = undefined;
    } else if (data?.pause === true && !cancelled && !resolvePause) {
      pauseRequested = true;
    }
  };
  try {
    const encode = (s) => new TextEncoder().encode(s);
    const args = [
      "onm",
      "--lang",
      lang,
      ...(conversion?.runReport ? ["report", "-"] :
        conversion?.regression ? ["regression", "-"] :
        conversion?.debugConfig ? ["editor-debug-config", conversion.debugConfig.user, conversion.debugConfig.document] :
        conversion?.transfers ? ["editor-transfers",conversion.transfers] : conversion?.cycles ? ["editor-cycles"] : conversion?.callHistory ? ["editor-call-history"] : conversion?.recursive ? ["editor-recursive"] : Number.isInteger(conversion?.portHelp) ? ["editor-port-help", String(conversion.portHelp)] : conversion?.bindImplementation ? ["editor-bind"] : conversion?.planTarget ? ["editor-plan", conversion.planTarget] : conversion?.conflicts ? ["editor-conflicts"] : conversion?.compare ? ["editor-diff"] : conversion?.syncCapture ? ["daq","sync","-"] : conversion?.signalAnalysis ? ["editor-signal"] : conversion?.measurement ? ["editor-measurement"] : conversion?.state ? ["editor-state"] : conversion?.bridge ? ["editor-bridge",conversion.bridge,conversion.target] : conversion?.daq ? ["daq","simulate","-"] : conversion?.plugin ? ["editor-plugin", conversion.plugin] : conversion ? ["editor-convert", conversion.action, conversion.language] : [debug
        ? "editor-debug"
        : run
          ? controlled ? "editor-run-cancellable" : "editor-run"
          : draft
            ? "editor-draft"
            : "editor-check-ui"]),
    ].map((s) => encode(s + "\0"));
    let bytes = new Uint8Array(input),
      streams = [[], [], []];
    if (controlled) {
      const framed = new Uint8Array(bytes.length + 4);
      new DataView(framed.buffer).setUint32(0, bytes.length, true);
      framed.set(bytes, 4);
      bytes = framed;
    }
    let offset = 0,
      memory;
    const session =
      debug && debugTransport(debug, () => memory.buffer.byteLength);
    const view = () => new DataView(memory.buffer);
    const put = (p, v) => view().setUint32(p, v, true);
    const get = (p) => view().getUint32(p, true);
    // Only Rust-generated progress lines are consumed. Preserve diagnostics.
    const decoder=new TextDecoder();
    let pending="", firstTick, sleeper;
    function progress(buf){
      pending+=decoder.decode(buf,{stream:true});
      let end;
      while((end=pending.indexOf("\n"))>=0){
        const line=pending.slice(0,end);
        pending=pending.slice(end+1);
        if(!line.startsWith("@daq ")){streams[2].push(encode(line+"\n"));continue;}
        const frame=JSON.parse(line.slice(5));
        firstTick??=performance.now();
        const delay=firstTick+frame.ms-performance.now();
        if(delay>0){
          // A private shared Wasm page allows a worker-only timed sleep.
          // No cross-origin isolation or UI thread blocking is required.
          sleeper??=new Int32Array(new WebAssembly.Memory({initial:1,maximum:1,shared:true}).buffer);
          Atomics.wait(sleeper,0,0,delay);
        }
        postMessage({frame});
      }
    }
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
          if (session && fd === 1) session.chunk(buf);
          else if(run && fd===2 && !session)progress(buf);
          else streams[fd].push(buf.slice());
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
          // WASI CLOCKID_MONOTONIC excludes only acknowledged run pauses.
          BigInt(Math.round((performance.now() - (id === 1 ? pausedMs : 0)) * 1e6)),
          true,
        );
        return 0;
      },
      proc_exit(code) {
        throw { code };
      },
    };
    if (session || controlled) {
      if (!WebAssembly.Suspending || !WebAssembly.promising) {
        postMessage({
          error:
            lang === "ja"
              ? "このブラウザーは WebAssembly JSPI に対応していません。"
              : "WebAssembly JSPI is unavailable in this browser.",
        });
        return;
      }
    }
    if (session) {
      wasi.fd_read = new WebAssembly.Suspending(async (...args) => {
        if (offset === bytes.length) {
          await session.wait();
          bytes = encode("go\n");
          offset = 0;
        }
        return transfer(...args, true);
      });
    } else if (controlled) {
      // Never append a control byte to the input read, even if WASI asks for
      // more bytes. Each subsequent read samples the latch exactly once.
      const signal = new Uint8Array(1);
      let polls = 0, lastYield = performance.now();
      wasi.fd_read = new WebAssembly.Suspending(async (...args) => {
        if (args[0] === 0 && offset === bytes.length) {
          polls++;
          if (polls === 2) postMessage({checkpoint:true});
          if (polls === 2 || performance.now() - lastYield >= 8) {
            await new Promise(resolve => setTimeout(resolve, 0));
            lastYield = performance.now();
          }
          if (pauseRequested && !cancelled) {
            pauseRequested = false;
            const since = performance.now();
            await new Promise(resolve => {
              resolvePause = resolve;
              postMessage({paused:++ticket});
            });
            lastYield = performance.now();
            pausedMs += lastYield - since;
          }
          signal[0] = cancelled ? 1 : 0;
          bytes = signal;
          offset = 0;
        }
        return transfer(...args, true);
      });
    }
    const { instance } = await WebAssembly.instantiate(
      engineBytes(),
      { wasi_snapshot_preview1: wasi },
    );
    memory = instance.exports.memory;
    try {
      if (session || controlled) await WebAssembly.promising(instance.exports._start)();
      else instance.exports._start();
    } catch (e) {
      if (e.code === undefined) throw e;
    }
    if(pending)streams[2].push(encode(pending));
    const error = await new Blob(streams[2]).text();
    if (session) return session.finish(error);
    postMessage(
      error ? { error } : JSON.parse(await new Blob(streams[1]).text()),
    );
  } catch (e) {
    postMessage({ error: String(e) });
  }
};

# Open Node Master (ONM)

[Product](docs/PRODUCT.md) · [Design](docs/DESIGN.md) · [Security](docs/SECURITY.md)

ONM is an independent, open-source, Rust-first visual programming environment for research, measurement, automation and general-purpose development. It aims to connect node graphs, text-based code and AI-assisted programming.

## Try the offline editor

With Rust and Python 3.10 or newer installed, run these commands from the repository root.

```sh
rustup target add wasm32-wasip1
python3 editor/build.py
```

Open the HTML file printed by the build in a desktop browser. Choose **EN** and run **bilingual**. The initial value for “測定開始” produces **42**. See [first steps](docs/phase3.md), [acceptance scenarios](docs/requirements/scenarios.md) and the [development log](docs/development-progress.md).

<details>
<summary>Features and guides by phase</summary>

> [Show arithmetic input roles and highlight invalid division wires](docs/phase11ia.md)

> [Run the migration UI workflow checks](docs/phase11hz.md)

> [Edit the displayed case key from its frame](docs/phase11hy.md)

> [Draw a case structure around existing operations](docs/phase11hx.md)

> [Append steps and cleanup in the sequence overview](docs/phase11hw.md)

> [Draw a sequence around existing operations](docs/phase11hv.md)

> [Choose the result of a branch or step in place](docs/phase11hu.md)

> [Show expected types on subgraph input pins](docs/phase11ht.md)

> [Open the palette inside an expanded region](docs/phase11hs.md)

> [Drop palette nodes into branches and steps](docs/phase11hr.md)

> [Move nodes inside branches and steps](docs/phase11hq.md)

> [Add and remove nodes inside branches and steps](docs/phase11hp.md)

> [Rewire branches, steps and cleanup in place](docs/phase11ho.md)

> [Draw For and While loops from the palette](docs/phase11hn.md)

> [Explain mismatches in the manual IME check](docs/phase11hm.md)

> [Guide manual Japanese IME checks](docs/phase11hl.md)

> [Watch Japanese input responsiveness from a separate process](docs/phase11hk.md)

> [Verify Japanese case targets against execution history](docs/phase11hj.md)

> [Debug a wire inside an expanded structure](docs/phase11hi.md)

> [Track data transfers in expanded structures](docs/phase11hh.md)

> [Debug branches and sequence steps from the parent](docs/phase11hg.md)

> [Disconnect unresolved inputs in expanded loops](docs/phase11hf.md)

> [Identify missing sources inside expanded structures](docs/phase11he.md)

> [Show arithmetic input errors inside expanded structures](docs/phase11hd.md)

> [Highlight cycle paths inside expanded structures](docs/phase11hc.md)

> [Edit constants in sequence steps and cleanup](docs/phase11hb.md)

> [Share the offline editor path across browser tests](docs/phase11ha.md)

> [Edit constants inside a branch preview](docs/phase11gz.md)

> [Return to the exact branch preview and viewport](docs/phase11gy.md)

> [Identify data types inside expanded structures](docs/phase11gx.md)

> [Inspect wiring inside a sequence step](docs/phase11gw.md)

> [Drop palette nodes directly inside expanded loops](docs/phase11gv.md)

> [Return to the same sequence step and viewport](docs/phase11gu.md)

> [Pause and resume an ordinary run at a checkpoint](docs/phase11gt.md)

> [Group Run, Stop and Pause above the shared workspace](docs/phase11gs.md)

> [Route around repositioned loop nodes](docs/phase11gr.md)

> [Show orthogonal connections and junctions inside loops and branches](docs/phase11gq.md)

> [Route orthogonal wires around expanded structures](docs/phase11gp.md)

> [Route expanded frame terminals at right angles](docs/phase11go.md)

> [Restore the selected case after editing](docs/phase11gn.md)

> [Verify extraction and debugging from a blank diagram](docs/phase11gm.md)

> [Choose registered case keys on the front panel](docs/phase11gl.md)

> [Find a wired text branch by searching for Case Structure](docs/phase11gk.md)

> [Return to an expanded loop without losing your place](docs/phase11gj.md)

> [Add iteration history while wrapping a For loop](docs/phase11gi.md)

> [Restore front panel work areas](docs/phase11gh.md)

> [Move front panel controls by drag or keyboard](docs/phase11gg.md)

> [Place and save front panel controls on a grid](docs/phase11gf.md)

> [See state transfers and indexed array elements](docs/phase11ge.md)

> [Find count, iteration and stop on expanded loops](docs/phase11gd.md)

> [Inspect subgraph port names and required inputs on the diagram](docs/phase11gc.md)

> [Return from a subgraph to its exact call site](docs/phase11gb.md)

> [Enter an iteration count when wrapping a For loop](docs/phase11ga.md)

> [Verify addition, fan-out and type repair from a blank document](docs/phase11fz.md)

> [Locate terminals and controls without leaving the paired view](docs/phase11fy.md)

> [View the diagram and front panel side by side](docs/phase11fx.md)

> [Identify incompatible arithmetic inputs during validation](docs/phase11fw.md)

> [Set probes and breakpoints directly on wires](docs/phase11fv.md)

> [Separate overlapping vertical wire runs](docs/phase11fu.md)

> [Mark missing sources at the affected inputs](docs/phase11ft.md)

> [Highlight detected cycles on the diagram](docs/phase11fs.md)

> [Distinguish wire junctions from crossings](docs/phase11fr.md)

> [Distinguish data types by wire color, weight and terminal shape](docs/phase11fq.md)

> [Use right angles for automatic data wires](docs/phase11fp.md)

> [Navigate between front panel items and diagram terminals](docs/phase11fo.md)

> [Add controls and indicators on the front panel](docs/phase11fn.md)

> [Find functions and structures on the diagram](docs/phase11fm.md)

> [Step out of a selected call](docs/phase11fl.md)

> [Debug loop nodes from the context menu](docs/phase11fk.md)

> [Show transfer counts inside expanded loops](docs/phase11fj.md)

> [Debug inside expanded For and While loops](docs/phase11fi.md)

> [Collect loop values by wiring to the For border](docs/phase11fh.md)

> [Inspect and save the latest run timings](docs/phase11fg.md)

> [Browse reports by run ID](docs/phase11ff.md)

> [Summarize measurements and tests by run ID](docs/phase11fe.md)

> [Compare values from the latest run](docs/phase11fd.md)

> [Compare reference and measured values offline](docs/phase11fc.md)

> [Regression comparison with tolerances](docs/phase11fb.md)

> [Inspect earlier probe outputs](docs/phase11fa.md)

> [Save and restore breakpoints and probes](docs/phase11ez.md)

> [Validate debug settings by user and document](docs/phase11ey.md)

> [Observed transfers per input](docs/phase11ex.md)

> [Replay and export debugger wire transfers](docs/phase11ew.md)

> [Replay recorded wire transfers](docs/phase11ev.md)

> [Record observed input transfers](docs/phase11eu.md)

> [Count wire transfers and compute replay times](docs/phase11et.md)

> [Collect values from every For iteration](docs/phase11es.md)

> [Choose how a second For inlet handles unequal lengths](docs/phase11er.md)

> [Feed array elements into an existing For loop](docs/phase11eq.md)

> [Navigate from cycle paths to their targets](docs/phase11ep.md)

> [Trace dependency cycles edge by edge](docs/phase11eo.md)

> [Preserve enum item and case drafts](docs/phase11en.md)

> [Keep case drafts across language changes](docs/phase11em.md)

> [Page through large text case editors](docs/phase11el.md)

> [Focus the previewed case when editing](docs/phase11ek.md)

> [Find cases across all pages](docs/phase11ej.md)

> [Nudge loop nodes and restore automatic layout](docs/phase11ei.md)

> [Move nodes inside expanded loops](docs/phase11eh.md)

> [Remove an unused input on a loop frame](docs/phase11eg.md)

> [Save debugger events as JSON](docs/phase11ef.md)

> [Inspect call history in the debugger](docs/phase11ee.md)

> [Record call events during debugging](docs/phase11ed.md)

> [Track call parents and asynchronous origins](docs/phase11ec.md)

> [Inspect measured jitter and overruns](docs/phase11eb.md)

> [Measure periodic subgraph calls in CSV](docs/phase11ea.md)

> [Schedule periodic regions with a fixed phase](docs/phase11dz.md)

> [Reconnect call inputs by port ID](docs/phase11dy.md)

> [Bind arguments by stable port ID](docs/phase11dx.md)

> [Try bounded recursion in the editor](docs/phase11dw.md)

> [Run bounded recursive calls from the CLI](docs/phase11dv.md)

> [Bound self and mutual recursion](docs/phase11du.md)

> [Cancel a single subgraph invocation](docs/phase11dt.md)

> [Open port help from a call node](docs/phase11ds.md)

> [Describe subgraph ports without execution](docs/phase11dr.md)

> [Invoke registered versions with a checked signature](docs/phase11dq.md)

> [Run isolated subgraph invocations](docs/phase11dp.md)

> [Queue and cancel non-reentrant calls](docs/phase11do.md)

> [Preview call targets and casts](docs/phase11dn.md)

> [Bind calls from wired input types](docs/phase11dm.md)

> [Select subgraphs by input type](docs/phase11dl.md)

> [Repair multiple missing references](docs/phase11dk.md)

> [Repair missing subgraphs](docs/phase11dj.md)

> [Target plan viewer](docs/phase11di.md)

> [Target-specific execution plans](docs/phase11dh.md)

> [Output margins and minimum sizes](docs/phase11dg.md)

> [Detached output monitor](docs/phase11df.md)

> [Multi-file search and replacement copies](docs/phase11de.md)

> [Find and replace labels and annotations](docs/phase11dd.md)

> [Collapsible subgraph tree](docs/phase11dc.md)

> [Front panel tabs](docs/phase11db.md)

> [Momentary buttons and input locks](docs/phase11da.md)

> [Input bounds and correction notices](docs/phase11cz.md)

> [Project-relative paths](docs/phase11cy.md)

> [Output unit labels](docs/phase11cx.md)

> [Timed waveforms and gaps](docs/phase11cw.md)

> [RGBA8 image viewer](docs/phase11cv.md)

> [Rolling charts for simulated acquisition](docs/phase11cu.md)

> [Plot XY pairs in acquisition order](docs/phase11ct.md)

> [Inspect two-dimensional arrays as tables](docs/phase11cs.md)

> [Display precision for numeric outputs](docs/phase11cr.md)

> [Front panel output gauges](docs/phase11cq.md)

> [Adjust values with a rotary dial](docs/phase11cp.md)

> [Front panel numeric sliders](docs/phase11co.md)

> [Wire inside nested loops](docs/phase11cn.md)

> [Edit loop constants inside subgraphs](docs/phase11cm.md)

> [View timestamps in a time zone](docs/phase11cl.md)

> [Inspect three-way conflicts in the editor](docs/phase11ck.md)

> [Three-way conflict detection](docs/phase11cj.md)

> [Compare the current diagram with an older file](docs/phase11ci.md)

> [Compare graph and layout changes](docs/phase11ch.md)

> [Subgraph dependencies](docs/phase11cg.md)

> [Stop browser loops with cleanup](docs/phase11cf.md)

> [Run sequence cleanup on cancellation](docs/phase11ce.md)

> [Preview branch diagrams in place](docs/phase11cd.md)

> [Create runnable branches from the palette](docs/phase11cc.md)

> [Find branches by key or target ID](docs/phase11cb.md)

> [Edit Boolean and text branch mappings](docs/phase11ca.md)

> [Execute only the selected branch](docs/phase11bz.md)

> [Explain connection choices on hover and focus](docs/phase11by.md)

> [Check connections while dragging](docs/phase11bx.md)

> [Drag wires inside expanded loops](docs/phase11bw.md)

> [Edit numeric array constants inside loops](docs/phase11bv.md)

> [Edit multiline text inside loops](docs/phase11bu.md)

> [Edit Boolean constants inside expanded loops](docs/phase11bt.md)

> [Read the previous committed value with Feedback](docs/phase11bs.md)

> [Check and run a project by condition](docs/phase11br.md)

> [Select one region from build conditions](docs/phase11bq.md)

> [Wire the next value and stop condition in place](docs/phase11bp.md)

> [Remove disconnected nodes inside loops](docs/phase11bo.md)

> [Add nodes inside expanded loops](docs/phase11bn.md)

> [Disconnect individual inputs inside a loop](docs/phase11bm.md)

> [Connect nodes inside an expanded loop](docs/phase11bl.md)

> [Connect arrays and text to loop operands](docs/phase11bk.md)

> [Wire parent outputs into open loop inputs](docs/phase11bj.md)

> [Inspect enum cases by item ID](docs/phase11bi.md)

> [Route wires around expanded frames](docs/phase11bh.md) · Keep automatic data wires visible.

> [Edit loop constants in place](docs/phase11bg.md) · Adjust a number while keeping parent wiring in view.

> [Open loop stop settings](docs/phase11bf.md) · Jump directly to the While condition or For early exit setting.

> [Add outputs on a For frame](docs/phase11be.md) · Show all iterations or collect selected values.

> [Expand a sequence](docs/phase11bd.md) · Open any stage or cleanup directly from the parent graph.

> [Inspect string cases in place](docs/phase11bc.md) · Browse exact keys and values alongside the parent wiring.

> [Collect Boolean values](docs/phase11bb.md) · Keep false samples independently of the acceptance flag.

> [Typed numeric collections](docs/phase11ba.md) · Preserve integer and f32 types even when no samples match.

> [Set up conditional collection](docs/phase11az.md) · Choose a numeric value and an acceptance condition from the For menu.

> [Conditional collection](docs/phase11ay.md) · Collect numeric values only from matching iterations.

> [Early exit from a For loop](docs/phase11ax.md) · Stop on a Boolean condition and read the completed count.

> [Build a dot product loop](docs/phase11aw.md) · Select two numeric arrays and choose how to handle unequal lengths.

> [Iterate over multiple arrays](docs/phase11av.md) · Reject unequal lengths by default or explicitly select the shortest.

> [Show iteration history](docs/phase11au.md) · Inspect each updated value alongside the final result.

> [Limit the number of elements to sum](docs/phase11at.md) · Set an iteration limit when generating a For loop.

> [Indexed For inputs](docs/phase11as.md) · Read individual elements without copying the entire fixed array on each iteration.

> [Sum an array in a For loop](docs/phase11ar.md) · Generate an editable loop from a numeric array.

> [Add fixed loop inputs](docs/phase11aq.md) · Wire a parent value to the frame and reuse it across iterations.

> [Shift-drag to select nodes](docs/phase11ap.md) · Right-click the selection to wrap it in a loop.

> [Wrap existing nodes in For or While loops](docs/phase11ao.md) · Try the wrap_loop example.

> [Phase 11AO sets](docs/phase11ao.md) · Deduplicate integer and Boolean arrays and check membership.

> [Expand a loop in its parent graph](docs/phase11an.md) · Inspect the body alongside parent wiring.

> [Phase 11AN byte sequences](docs/phase11an.md) · Pack and unpack u8 arrays without text decoding.

> [Loop terminals](docs/phase11am.md) · Wire state, iteration and stop conditions on the loop border.

> [Phase 11AM timestamps and epochs](docs/phase11am.md) · Convert UTC timestamps between 1904 and 1970 epochs.

> [Phase 11AL path classification](docs/phase11al.md) · Classify POSIX and Windows paths without filesystem access.

> [Phase 11AK bit sets](docs/phase11ak.md) · Build a bit set from a list of positions.

> [Phase 11AJ fixed-point numbers](docs/phase11aj.md) · Keep fixed-point values exact at their declared width.

> [Phase 11AI stacking and padding](docs/phase11ai.md) · Stack numeric arrays and identify padded cells.

> [Phase 11AH complex numbers](docs/phase11ah.md) · Build a complex number and inspect both components.

> [Phase 11AG reproducible simulation](docs/phase11ag.md) · Resume a simulation from an explicit generator state.

> [Phase 11AF rounding](docs/phase11af.md) · Round ties to even or choose a direction.

> [Phase 11AE real functions](docs/phase11ae.md) · Calculate powers, roots, logarithms and trigonometric functions.

> [Phase 11AD integer division and unary operations](docs/phase11ad.md) · Choose how to round integer division and inspect the remainder.

> [Phase 11AC selection masks](docs/phase11ac.md) · Filter numeric arrays and return original indices.

> [Phase 11AB text editing](docs/phase11ab.md) · Replace text, change case and trim Unicode whitespace.

> [Phase 11AA sampling](docs/phase11aa.md) · Sample at a fixed stride or separate interleaved channels.

> [Phase 11Z bit fields](docs/phase11z.md) · Shift, rotate and extract unsigned bits.

> [Phase 11Y logic](docs/phase11y.md) · Compare boolean results with fixed-width integer operations.

> [Phase 11X bounds and selection](docs/phase11x.md) · Check ranges, clamp a value and select between computed results.

> [Phase 11W comparisons](docs/phase11w.md) · Compare numbers, text, booleans and optional indices.

> [Phase 11V numeric and text search](docs/phase11v.md) · Distinguish the first match at zero from no match.

> [Phase 11U extrema and indices](docs/phase11u.md) · Read minimum and maximum values and the index of their first occurrence.

> [Phase 11T returning removed elements](docs/phase11t.md) · Delete a range or extract a row or column and keep both outputs.

> [Phase 11S numeric sequence order](docs/phase11s.md) · Sort stably, rotate and preserve the first occurrence of each value.

> [Phase 11R tensor ranges](docs/phase11r.md) · Select a range, insert a sequence and join arrays along one axis.

> [Phase 11Q array editing](docs/phase11q.md) · Fill a tensor, replace a single value and reverse an axis.

> [Phase 11P case editing](docs/phase11p.md) · Preserve selected text on IME cancellation and prevent accidental execution.

> [Phase 11O matrix operations](docs/phase11o.md) · Read dimensions and compare reshape with transpose.

> [Phase 11N multidimensional arrays](docs/phase11n.md) · Pass a matrix to a subgraph and select elements or slices.

> [Phase 11M correction and comparison](docs/phase11m.md) · Check inclusive thresholds and identify missing subgraph inputs.

> [Phase 11L UTF-8 and bytes](docs/phase11l.md) · Encode, decode and slice by Unicode scalar or byte position.

> [Phase 11K synchronized capture](docs/phase11k.md) · Simulate output, images, retriggers and deadlines.

> [Phase 11H waveforms and FFT](docs/phase11h.md) · Plot timestamped samples and inspect round-trip error.

> [Phase 11G CSV column mean](docs/phase11g.md) · Average a column or combine matching rows across files.

> [Phase 11F one-shot event waits](docs/phase11f.md) · Run the Rust example for state changes and virtual deadlines.

> [Phase 11E wire routes and annotations](docs/phase11e.md) · Save waypoints and notes for each graph.

> [Phase 11D enum cases and alignment](docs/phase11d.md) · Rename and reorder items without changing their IDs or wiring.

> [Phase 11C multiple diagnostics](docs/phase11c.md) · Inspect failures in both the main step and its cleanup.

> [Phase 11A stateful subgraphs](docs/phase11a.md) · Inspect state revisions and change events with the accumulator example.

> [Phase 10.9 timing](docs/phase109.md) · Compare virtual wait modes, measure parallel loops and inspect jitter in a local CSV viewer.

> [Phase 10.8 concurrency](docs/phase108.md) · Run the pipeline example or stream virtual DAQ frames through a bounded recorder with independent preview.

> [Phase 10.7 numeric types](docs/phase107.md) · Checked integer arithmetic, mixed types, explicit conversion and typed measurement files.

> [Phase 10.6 fixes](docs/phase106.md) · Synchronized recording, array inputs to subgraphs, selection duplication and integer precision.

> [Phase 10.5 audit](docs/audit/phase105/README.md) · Assessment of 454 requirements, test evidence and reproducible findings (Japanese).

> [Phase 10 measurement bridge](docs/phase10.md) · Import and export timed measurements, review migration candidates and use the optional TDMS adapter.

> [Phase 9.5 acquisition](docs/phase95.md) · Run synchronized virtual DAQ nodes and export timed CSV samples.

> [Phase 9 virtual DAQ](docs/phase9.md) · Simulate triggered acquisition and insert recorded arrays into Main.

> [Phase 8 SDK](docs/phase8.md) · Package a subgraph, inspect its ports and insert a local copy. Includes Rust and Python examples.

> [Phase 7.5 conversion examples](docs/phase75.md) · Try 14 Python and Rust examples including accumulator loops, text cases, arrays and multiple return values.

> [Phase 7 conversion](docs/phase7.md) · Import scalar Python and Rust functions as subgraphs. Export supported diagrams from the offline editor or CLI.

> [Phase 6 MCP](docs/mcp.md) · Generate a local configuration, inspect wiring, preview edits and run a pinned graph. Includes a [Python client](docs/mcp-client.md).

> [Phase 5 debugger](docs/phase5.md) · Live breakpoints, stepping, probes and execution metrics in a JSPI-capable browser. No hardware access.

</details>

[Phase 2.5 guide and examples](docs/phase25.md) · [Two-output subgraph](examples/phase25/inspection.onm)

## Goals

- Support Japanese and English from the first release, including UI labels, search and diagnostics. Keep project data in UTF-8 and preserve IDs across language changes.
- Dataflow execution, parallel scheduling and explicit execution order.
- Independent GUI, execution engine and common APIs; Windows, macOS, Linux, iOS/iPadOS, Android, with web under consideration.
- Text-based `.onm` projects: UTF-8 JSON, stable node IDs, versioned JSON Schema, separate graph and layout.
- Bidirectional source-code conversion through a typed intermediate representation (IR); Rust and Python first.
- Vendor-neutral MCP server and client, with scoped permissions and explicit execution control.
- Extensible device and language integrations, CLI, profiling, Git-friendly projects and a LabVIEW data-exchange bridge.

UI framework: Dioxus is the first candidate; confirm it through a node-editor prototype and consider wgpu if needed. Direct VI import is not promised.

## Run the [Phase 2 examples](docs/phase2.md)

Prerequisite: Rust via rustup. The toolchain file selects stable Rust with rustfmt and Clippy.

```sh
cargo test --workspace --locked
cargo run -p onm-cli -- --version
cargo run --locked -p onm-cli -- --lang en --jobs 4 run examples/bilingual.onm
```

To develop in the cloud, open this repository in GitHub Codespaces. The included dev container installs the configured Rust toolchain. Codex and other coding agents should use `AGENTS.md`.

## Documentation

- [日本語 README](README.ja.md)
- [Architecture / 基本設計](docs/architecture.md)
- [File format / 保存形式](docs/file-format.md)
- [Conversion / 相互変換](docs/conversion.md)
- [MCP / AI連携](docs/mcp.md)
- [Roadmap / 開発計画](docs/roadmap.md)
- [Development workflow](docs/development.md)

## License and independence

Code: MIT OR Apache-2.0, at your option, subject to the respective notices. The official project is intended to be free of charge; the code licenses allow commercial use and redistribution. Brand assets are governed separately by [LICENSE-BRAND](LICENSE-BRAND). Third-party notices are tracked in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).

ONM is a tentative name. It is independent of NI and other software or hardware vendors. Product names are mentioned only for interoperability. No proprietary code, UI assets or file format reverse-engineering is included. Do not use this early foundation to control physical equipment.

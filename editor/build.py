"""Bundle the locked Rust engine, examples, palette and UI into an offline file."""
import base64
import html
import json
from pathlib import Path
import subprocess
import sys

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML

root = Path(__file__).resolve().parents[1]
ui = root / "editor"
output = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_HTML


def read(p):
    return p.read_text(encoding="utf-8")


def cargo(*args):
    return subprocess.check_output(["cargo", *args], cwd=root).decode()


def data(value):
    return json.dumps(value, ensure_ascii=False).replace("<", "\\u003c")


cargo("build", "--locked", "--release", "--target", "wasm32-wasip1", "-p", "onm-cli")
wasm = (root / "target/wasm32-wasip1/release/onm-cli.wasm").read_bytes()
catalog = cargo("run", "--locked", "-q", "-p", "onm-cli", "--", "search", "")
examples = {p.stem: json.loads(read(p)) for p in sorted((root / "examples").rglob("*.onm"))}
sync_plans = {p.stem: read(p) for p in sorted((root / "examples/sync").glob("*.json"))}
plans = {p.stem: json.loads(read(p)) for p in sorted((root / "examples/daq").glob("*.json"))}
sample = read(root / "examples/plugins/gain.onmp")
licenses = ["LICENSE-MIT", "LICENSE-APACHE", "LICENSE-BRAND", "THIRD-PARTY-LICENSES.txt"]
components = ["inner_menu", "inner_counts", "inner_debug", "report_view", "regression_view", "probe_history", "debug_settings", "transfer_view", "wire_issue", "cycle_wires", "cycle_view", "paged_cases", "case_find", "calls_view", "region_trace", "port_rewire", "recursive_view", "port_help", "bind_view", "target_view", "replace_labels", "rgba", "xy", "table_view", "gauge", "dial", "slider", "time_format", "compare", "dependencies", "branch_editor", "wave", "dashboard", "frames", "inline_loop", "inline_branch", "inline_case", "inline_sequence", "loop_view", "wrap_dialog", "array_limit", "collect_dialog", "marquee", "loop_inlet", "loop_outputs", "loop_stop", "loop_constant", "typed_wires", "panel_locate", "panel_positions", "panel_move", "panel_palette", "diagram_palette", "menu", "recovery", "tree", "debug", "debugbar", "markers", "watch", "mcp", "convert", "plugins", "daq", "bridge", "state", "enumeration", "annotations", "routes", "measurement", "signal", "sync_capture", "split_view"]
styles = "\n".join(read(ui / f"{name}.css") for name in ["style", *components])
scripts = "\n;\n".join(read(ui / f"{name}.js") for name in ["numeric", "range", "hold", "panel_tabs", "panel_mirror", "anchored", "tree_rows", "repair", "replace_model", "replace_files", "wave_trace", "history", "digits", "units", "app", "wrap_graph", "loop_input", "indexed_inlet", "loop_remove", "inner_positions", "inner_move", "inner_keyboard", "case_language", "array_loop", "pair_loop", "loop_history", "frame_route", "inner_wire", "inner_add", "inner_remove", "inner_terminal", "branch_starter", "collect_action", "files", "library", *components])
page = (read(ui / "index.html")
        .replace("/*CSS*/", styles)
        .replace("/*WORKER*/", "const WASM='" + base64.b64encode(wasm).decode() + "';\n" + read(ui / "worker.js"))
        .replace("/*APP*/", scripts)
        .replace("/*DATA*/", f"const syncPlans={data(sync_plans)}, daqPlans={data(plans)}, examples={data(examples)}, catalog={data(catalog)}, pluginSample={data(sample)};")
        .replace("<!--LICENSES-->", html.escape("\n".join(read(root / p) for p in licenses))))
output.write_text(page, encoding="utf-8")
print(output)

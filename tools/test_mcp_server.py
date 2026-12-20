"""Black-box stdio tests. Build onm-mcp first, then run with Python's mcp SDK."""
import asyncio
from contextlib import asynccontextmanager
from datetime import timedelta
import json
import os
from pathlib import Path
from tempfile import TemporaryDirectory

from mcp import ClientSession, StdioServerParameters, stdio_client

ROOT = Path(__file__).resolve().parents[1]
SERVER = ROOT / "target" / "debug" / ("onm-mcp.exe" if os.name == "nt" else "onm-mcp")
READ = {"onm_inspect", "onm_validate"}
EDIT = {"onm_preview", "onm_apply"}
RUN = {"onm_run"}
SAVE = {"onm_save"}
PRIVATE = "非公開の定数-Ω-275"
LABEL = "実験 か\u3099 / 測定値 🌡"
CHANGE = {"op": "set_label", "id": "voltage", "label": LABEL}
PATCH = {"revision": 0, "changes": [CHANGE]}


@asynccontextmanager
async def server(source, *flags):
    params = StdioServerParameters(
        command=str(SERVER), args=["--project", str(source), *map(str, flags)]
    )
    original = source.read_bytes()
    with (source.parent / "audit.log").open("w+", encoding="utf-8") as audit:
        async with stdio_client(params, errlog=audit) as (reader, writer):
            async with ClientSession(reader, writer, read_timeout_seconds=timedelta(seconds=10)) as client:
                await client.initialize()
                yield client
        audit.seek(0)
        log = audit.read()
        assert log.strip(), "expected a stderr audit record"
        assert PRIVATE not in log and LABEL not in log, "audit leaked a value or label"
    assert source.read_bytes() == original, "server modified the input file"


async def listed(client, expected):
    names = {t.name for t in (await client.list_tools()).tools}
    assert names == expected, (names, expected)


async def denied(client, name, args):
    result = await client.call_tool(name, args)
    assert result.isError, (name, result)
    assert PRIVATE not in result.model_dump_json(), "error leaked a constant"


async def ok(client, name, revision, args=None):
    result = await client.call_tool(name, args or {})
    assert not result.isError, (name, result)
    data = result.structuredContent
    if data is None:
        data = json.loads(result.content[0].text)
    assert data["revision"] == revision, (name, data)
    return data


async def inspect_nodes(client, revision):
    data = await ok(client, "onm_inspect", revision)
    assert PRIVATE not in json.dumps(data, ensure_ascii=False), "constant exposed"
    return {node["id"]: node for node in data["graph"]["nodes"]}


async def permissions(source, output):
    async with server(source) as client:
        await listed(client, set())
        # Invoke by name despite discovery filtering. Hiding a tool isn't authorization.
        for name, args in [
            ("onm_inspect", {}), ("onm_validate", {}),
            ("onm_preview", PATCH), ("onm_apply", PATCH),
            ("onm_save", {"revision": 0}), ("onm_run", {"revision": 0}),
        ]:
            await denied(client, name, args)

    async with server(source, "--read", "--lang", "en") as client:
        await listed(client, READ)
        await ok(client, "onm_validate", 0)
        await denied(client, "onm_apply", PATCH)
        await denied(client, "onm_run", {"revision": 0})
        assert (await inspect_nodes(client, 0))["voltage"]["label"] != LABEL

    async with server(source, "--edit") as client:
        await listed(client, EDIT)
        await denied(client, "onm_inspect", {})
        await ok(client, "onm_apply", 1, PATCH)
        await denied(client, "onm_save", {"revision": 1, "path": str(output)})
        await denied(client, "onm_save", {"revision": 1})
        await denied(client, "onm_run", {"revision": 1})
    assert not output.exists()

    async with server(source, "--run-revision", 0) as client:
        await listed(client, RUN)
        await denied(client, "onm_inspect", {})
        await denied(client, "onm_run", {"revision": 1})
        run = await ok(client, "onm_run", 0, {"revision": 0})
        assert run["outputs"] == {"show_temperature": 27.5, "show_status": True}


async def transactions(source, output):
    async with server(
        source, "--read", "--edit", "--output", output, "--run-revision", 0, "--lang", "ja"
    ) as client:
        await listed(client, READ | EDIT | RUN | SAVE)
        before = await inspect_nodes(client, 0)
        await ok(client, "onm_preview", 0, PATCH)
        assert await inspect_nodes(client, 0) == before
        invalid = {"revision": 0, "changes": [CHANGE, dict(CHANGE, id="missing")]}
        await denied(client, "onm_apply", invalid)
        # A syntactically valid batch can still fail final graph validation.
        wrong_type = {"op": "set_constant", "id": "voltage", "value": "not a number"}
        await denied(client, "onm_apply", {"revision": 0, "changes": [CHANGE, wrong_type]})
        assert await inspect_nodes(client, 0) == before, "partial patch escaped"
        await ok(client, "onm_run", 0, {"revision": 0})
        await ok(client, "onm_apply", 1, PATCH)
        await denied(client, "onm_apply", PATCH)
        await denied(client, "onm_preview", PATCH)
        await denied(client, "onm_save", {"revision": 0})
        for rev in (0, 1):
            await denied(client, "onm_run", {"revision": rev})
        assert not output.exists(), "preview or edit implicitly wrote the document"
        after = await inspect_nodes(client, 1)
        assert after == {**before, "voltage": dict(before["voltage"], label=LABEL)}
        await ok(client, "onm_validate", 1)
        alternate = output.with_name("not-granted.onm")
        await denied(client, "onm_save", {"revision": 1, "path": str(alternate)})
        assert not alternate.exists() and not output.exists()
        await ok(client, "onm_save", 1, {"revision": 1})
        snapshot = output.read_bytes()
        await denied(client, "onm_save", {"revision": 1})
        assert output.read_bytes() == snapshot
        saved = json.loads(snapshot)
        nodes = {node["id"]: node for node in saved["graph"]["nodes"]}
        assert nodes["voltage"]["label"] == LABEL
        assert nodes["private"]["op"]["constant"] == PRIVATE

    async with server(output, "--read") as client:
        assert (await inspect_nodes(client, 0))["voltage"]["label"] == LABEL


async def expiry(source):
    async with server(source, "--read", "--edit", "--run-revision", 0, "--ttl-seconds", 2) as client:
        await ok(client, "onm_validate", 0)
        await asyncio.sleep(2.1)
        await denied(client, "onm_inspect", {})
        await denied(client, "onm_apply", PATCH)
        await denied(client, "onm_run", {"revision": 0})


async def rewire(folder):
    source = folder / "bilingual.onm"
    source.write_bytes((ROOT / "examples/bilingual.onm").read_bytes())
    output = folder / "提案.onm"
    patch = {"revision": 0, "changes": [
        {"op": "add", "node": {"id": "extra", "label": "追加補正", "op": {"constant": 5}}},
        {"op": "connect", "id": "corrected", "index": 1, "source": "extra"},
    ]}
    async with server(source, "--edit", "--output", output) as client:
        await ok(client, "onm_preview", 0, patch)
        await ok(client, "onm_apply", 1, patch)
        await ok(client, "onm_save", 1, {"revision": 1})
    async with server(output, "--run-revision", 0) as client:
        result = await ok(client, "onm_run", 0, {"revision": 0})
        assert result["outputs"] == {"show_value": 45, "show_length": 4, "show_bytes": 12}


async def main():
    if not SERVER.is_file():
        raise SystemExit("Build first with cargo build --locked -p onm-mcp")
    with TemporaryDirectory(prefix="onm-mcp-") as temp:
        source = Path(temp) / "試験 原本.onm"
        output = Path(temp) / "複製.onm"
        doc = json.loads((ROOT / "examples/temperature.onm").read_text(encoding="utf-8"))
        doc["graph"]["nodes"].append({"id": "private", "op": {"constant": PRIVATE}})
        source.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf-8")
        await permissions(source, output)
        await transactions(source, output)
        await expiry(source)
        await rewire(Path(temp))
    print("OK: MCP grants, redaction, preview, atomic edits, conflicts, revision pinning, save, expiry")


if __name__ == "__main__":
    asyncio.run(main())

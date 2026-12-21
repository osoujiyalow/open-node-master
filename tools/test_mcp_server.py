"""Black-box stdio tests. Build onm-mcp first, then run with Python's mcp SDK."""
import asyncio
from contextlib import asynccontextmanager
from datetime import timedelta
import json
import os
from pathlib import Path
from tempfile import TemporaryDirectory, TemporaryFile

from mcp import ClientSession, StdioServerParameters, stdio_client

ROOT = Path(__file__).resolve().parents[1]
SERVER = ROOT / "target" / "debug" / ("onm-mcp.exe" if os.name == "nt" else "onm-mcp")
READ = {"onm_inspect", "onm_validate"}
EDIT = {"onm_preview", "onm_apply", "onm_undo"}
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
    with TemporaryFile(mode="w+", encoding="utf-8") as audit:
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


async def denied(client, name, args, code=None):
    result = await client.call_tool(name, args)
    assert result.isError, (name, result)
    assert PRIVATE not in result.model_dump_json(), "error leaked a constant"
    if code is not None:
        error = json.loads(result.content[0].text)
        assert error["code"] == code, (name, error)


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
            ("onm_preview", PATCH), ("onm_apply", PATCH), ("onm_undo", {"revision": 0}),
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
        await denied(client, "onm_positions", {"revision": 0}, "DENIED")
        await denied(client, "onm_inspect", {})
        await ok(client, "onm_apply", 1, PATCH)
        await denied(client, "onm_save", {"revision": 1, "path": str(output)})
        await denied(client, "onm_save", {"revision": 1})
        await denied(client, "onm_run", {"revision": 1})
        assert (await ok(client, "onm_undo", 2, {"revision": 1}))["undone"] is True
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
        await listed(client, READ | EDIT | {"onm_positions"} | RUN | SAVE)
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


async def placement(source):
    """Scenario 9. Only the simulated temperature example is ever executed."""
    folder = source.parent
    original = folder / "移動前.onm"
    output = folder / "移動後.onm"
    # Compare canonical v2 files so a v1 migration cannot obscure layout changes.
    async with server(source, "--edit", "--output", original) as client:
        await listed(client, EDIT | SAVE)
        await ok(client, "onm_save", 0, {"revision": 0})

    move = {"op": "move", "id": "voltage", "dx": 15, "dy": -12}
    patch = {"revision": 0, "changes": [move]}
    device = {"revision": 0, "target": "mock", "value": 1}
    async with server(original, "--read") as client:
        before = await ok(client, "onm_inspect", 0)
        assert "positions" not in before
        await denied(client, "onm_positions", {"revision": 0}, "DENIED")
        assert PRIVATE not in json.dumps(before, ensure_ascii=False)
        for name, args in [
            ("onm_preview", patch), ("onm_apply", patch), ("onm_undo", {"revision": 0}),
            ("onm_run", {"revision": 0}), ("onm_device_write", device),
            ("onm_save", {"revision": 0}),
        ]:
            await denied(client, name, args, "DENIED")
        assert await ok(client, "onm_inspect", 0) == before
    assert not output.exists()

    async with server(original, "--read", "--edit", "--output", output, "--run-revision", 0) as client:
        assert (await ok(client, "onm_undo", 0, {"revision": 0}))["undone"] is False
        preview = await ok(client, "onm_preview", 0, patch)
        assert preview["applied"] is False and preview["changes"] == 1
        invalid = {"revision": 0, "changes": [move, dict(move, id="missing")]}
        await denied(client, "onm_apply", invalid)
        assert (await ok(client, "onm_undo", 0, {"revision": 0}))["undone"] is False
        assert await ok(client, "onm_inspect", 0) == before
        initial = await ok(client, "onm_run", 0, {"revision": 0})
        assert not output.exists()
        applied = await ok(client, "onm_apply", 1, patch)
        assert applied["applied"] is True
        await denied(client, "onm_undo", {"revision": 0}, "CONFLICT")
        after = await ok(client, "onm_inspect", 1)
        assert after == dict(before, revision=1)
        moved = await ok(client, "onm_positions", 1, {"revision": 1})
        assert moved["positions"]["main"]["voltage"] == {"x": 35, "y": 28}
        expected = json.loads(original.read_bytes())
        expected["layout"]["onm3"]["main"]["voltage"].update(x=35, y=28)
        await ok(client, "onm_save", 1, {"revision": 1})
        assert json.loads(output.read_bytes()) == expected

        # Keep the original editing session alive while verifying the saved copy.
        async with server(output, "--read", "--run-revision", 0) as reopened:
            await listed(reopened, READ | RUN)
            assert await ok(reopened, "onm_inspect", 0) == dict(after, revision=0)
            await denied(reopened, "onm_device_write", device, "DENIED")
            await denied(reopened, "onm_undo", {"revision": 0}, "DENIED")
            assert await ok(reopened, "onm_run", 0, {"revision": 0}) == initial

        assert (await ok(client, "onm_undo", 2, {"revision": 1}))["undone"] is True
        assert await ok(client, "onm_inspect", 2) == dict(before, revision=2)
        restored = await ok(client, "onm_positions", 2, {"revision": 2})
        assert restored["positions"]["main"]["voltage"] == {"x": 20, "y": 40}
        await listed(client, READ | EDIT | {"onm_positions"})
        for rev in (0, 1, 2):
            await denied(client, "onm_run", {"revision": rev}, "DENIED")
        assert (await ok(client, "onm_undo", 2, {"revision": 2}))["undone"] is False
        await denied(client, "onm_save", {"revision": 2}, "DENIED")
        assert json.loads(output.read_bytes()) == expected


async def expiry(source):
    async with server(source, "--read", "--edit", "--run-revision", 0, "--ttl-seconds", 2) as client:
        await ok(client, "onm_validate", 0)
        await asyncio.sleep(2.1)
        await denied(client, "onm_undo", {"revision": 0}, "EXPIRED")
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
        doc["layout"] = {
            "onm3": {"main": {"voltage": {"x": 20, "y": 40}, "limit": {"x": 40, "y": 320}}},
            "unrelated": {"note": PRIVATE},
        }
        source.write_text(json.dumps(doc, ensure_ascii=False), encoding="utf-8")
        await permissions(source, output)
        await transactions(source, output)
        await placement(source)
        await expiry(source)
        await rewire(Path(temp))
    print("OK: MCP grants, redaction, preview, atomic edits, move, undo, conflicts, revision pinning, save, expiry")


if __name__ == "__main__":
    asyncio.run(main())

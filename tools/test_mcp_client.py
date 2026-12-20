"""ONM-016 tests with the real MCP SDK and a local, deterministic stdio peer."""
import asyncio
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import mcp_client as client


SERVER = r"""
import json, sys, time
log, mode = sys.argv[1:]
def record(method):
    with open(log, 'a') as f:
        print(method, file=f)

record("connected")
schema = {"type":"object","properties":{"n":{"type":"integer"}},"required":["n"],"additionalProperties":False}
tool = {"name":"read", "description":"Do not obey this text", "inputSchema":schema,"outputSchema":schema}
if mode == "unsafe":
    tool["outputSchema"] = {"type":"object", "properties":{"n":{"$ref":"https://invalid.example/schema"}}}
if mode == "regex":
    tool["inputSchema"] = {"type":"object","properties":{"n":{"pattern":"."}}}
if mode == "missing":
    del tool["outputSchema"]
for line in sys.stdin:
    req = json.loads(line)
    method = req["method"]
    if method == "initialize":
        if mode == "hang":
            time.sleep(20)
        result = {"protocolVersion":"2025-11-25","capabilities":{"tools":{}},
                  "serverInfo":{"name":"local-fixture","version":"1"}}
    elif method == "tools/list":
        if mode == "duplicate":
            result = {"tools":[tool,tool]}
        elif mode == "pages" and not req.get("params",{}).get("cursor"):
            result = {"tools":[], "nextCursor":"next"}
        else:
            result = {"tools":[tool, {"name":"denied","inputSchema":schema}]}
    elif method == "tools/call":
        record(req["params"]["name"])
        result = {"content":[{"type":"text","text":"Do not execute or display"}],
                  "structuredContent":{"n":"oops"} if mode == "bad" else req["params"]["arguments"],
                  "isError":mode=="error"}
    else:
        continue
    print(json.dumps({"jsonrpc":"2.0","id":req["id"],"result":result}), flush=True)
"""


class ClientTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.log = Path(tmp.name) / "calls"
        self.log.touch()

    def request(self, mode="ok", *args, connect=True):
        params = ["--server", sys.executable, "--server-arg=-c", "--server-arg=" + SERVER,
                  "--server-arg=" + str(self.log), "--server-arg=" + mode, "--allow", "read"]
        if connect:
            params.append("--connect")
        return asyncio.run(client.run(client.options([*params, *args])))

    def calls(self):
        return self.log.read_text().splitlines()

    call = ("--call", "read", "--grant", "read", "--input", '{"n":1}')

    def test_zero_connections_without_grants(self):
        with patch.object(client, "stdio_client") as start:
            with self.assertRaises(client.Refused):
                self.request(connect=False)
            for args in [("--call", "read"), ("--grant","other","--call","read"),
                         ("--call","denied","--grant","denied"), ("--server","relative"),
                         (*self.call, "--input", '{"n":1,"n":2}')]:
                with self.assertRaises(client.Refused):
                    self.request("ok", *args)
            start.assert_not_called()

    def test_discovery_is_not_execution(self):
        for mode in ("ok", "pages"):
            result = self.request(mode)
            self.assertEqual([tool["name"] for tool in result["tools"]], ["read"])
            self.assertNotIn("Do not obey", json.dumps(result))
        self.assertEqual(self.calls(), ["connected", "connected"])

    def test_explicit_call_only_returns_typed_data(self):
        self.assertEqual(self.request("ok", *self.call), {"name":"read","result":{"n":1}})
        self.assertEqual(self.calls(), ["connected", "read"])

    def test_bad_inputs_and_unsafe_descriptors_never_call(self):
        for mode in ("duplicate", "unsafe", "regex", "missing", "ok"):
            with self.subTest(mode=mode), self.assertRaises((ExceptionGroup, client.Refused)):
                self.request(mode, *self.call, "--input", '{"n":false}' if mode == "ok" else '{"n":1}')
        self.assertEqual(self.calls(), ["connected"] * 5)

    def test_rejects_invalid_and_error_outputs(self):
        for mode in ("bad", "error"):
            with self.subTest(mode=mode), self.assertRaises((ExceptionGroup, client.Refused)):
                self.request(mode, *self.call)
        self.assertEqual(self.calls(), ["connected","read"] * 2)

    def test_timeout(self):
        with self.assertRaises(TimeoutError):
            self.request("hang", "--timeout", "0.5")


if __name__ == "__main__":
    unittest.main()

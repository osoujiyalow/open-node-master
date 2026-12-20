"""ONM-016: one explicitly authorized, local MCP stdio session."""
import argparse
import asyncio
import json
import logging
import os
from pathlib import Path
import re
import sys

from jsonschema import Draft202012Validator
from mcp import ClientSession, StdioServerParameters, types
from mcp.client.stdio import stdio_client


class Refused(ValueError):
    """Safe diagnostics only. Never relay arbitrary server messages as instructions."""


def encode(value):
    return json.dumps(value, ensure_ascii=True, allow_nan=False, separators=(",", ":"))


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise Refused("Duplicate input key")
    return obj


def check_size(value, limit=1_048_576):
    if len(encode(value)) > limit:
        raise Refused("Message too large")


# Reject references, regular expressions and unknown schema dialects before
# constructing a validator. Only traverse actual subschemas, not property names.
SCHEMA_KEYS = {
    "type", "title", "description", "default", "properties", "required",
    "additionalProperties", "items", "anyOf", "oneOf", "enum", "const",
    "minimum", "maximum", "exclusiveMinimum", "exclusiveMaximum",
    "minLength", "maxLength", "minItems", "maxItems", "minProperties", "maxProperties",
}


def check_schema(schema, depth=0):
    if depth > 12 or not isinstance(schema, dict) or schema.keys() - SCHEMA_KEYS:
        raise Refused("Unsupported schema")
    if depth == 0:
        check_size(schema, 65536)
        if schema.get("type") != "object":
            raise Refused("An object schema is required")
    for child in schema.get("properties", {}).values():
        check_schema(child, depth + 1)
    for key in ("items", "additionalProperties"):
        if key in schema and not isinstance(schema[key], bool):
            check_schema(schema[key], depth + 1)
    for key in ("oneOf", "anyOf"):
        for child in schema.get(key, []):
            check_schema(child, depth + 1)
    if depth == 0:
        Draft202012Validator.check_schema(schema)


async def exchange(session, allowed, call, arguments):
    await session.initialize()
    tools = {}
    page = None
    for _ in range(16):
        listing = await session.list_tools(params=page)
        if len(listing.tools) > 256:
            raise Refused("Too many tools")
        for tool in listing.tools:
            if tool.name not in allowed:
                continue
            if tool.name in tools:
                raise Refused("Duplicate tool name")
            check_schema(tool.inputSchema)
            check_schema(tool.outputSchema)
            tools[tool.name] = dict(name=tool.name, inputSchema=tool.inputSchema,
                                    outputSchema=tool.outputSchema)
        if not listing.nextCursor:
            break
        page = types.PaginatedRequestParams(cursor=listing.nextCursor)
    else:
        raise Refused("Too many pages")
    if call is None:
        return {"tools": list(tools.values())}
    if call not in tools:
        raise Refused("Requested tool not found")
    descriptor = tools[call]
    if not Draft202012Validator(descriptor["inputSchema"]).is_valid(arguments):
        raise Refused("Invalid tool input")
    # Use the SDK's typed request with the exact schemas checked above. Never
    # re-discover a schema on demand, follow resource links, or parse free text.
    request = types.CallToolRequest(params=types.CallToolRequestParams(name=call, arguments=arguments))
    response = await session.send_request(types.ClientRequest(request), types.CallToolResult)
    if response.isError or response.structuredContent is None:
        raise Refused("Tool failed or missing structured result")
    value = response.structuredContent
    check_size(value)
    if not Draft202012Validator(descriptor["outputSchema"]).is_valid(value):
        raise Refused("Invalid tool output")
    return {"name": call, "result": value}


def options(argv):
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("--server", type=Path, required=True)
    p.add_argument("--server-arg", action="append", default=[])
    p.add_argument("--connect", action="store_true")
    p.add_argument("--allow", action="append", default=[])
    p.add_argument("--grant")
    p.add_argument("--call")
    p.add_argument("--input")
    p.add_argument("--timeout", type=float, default=10)
    return p.parse_args(argv)


async def run(opts):
    if not opts.connect:
        raise Refused("Missing --connect")
    if not opts.allow or len(opts.allow) > 64 or any(
        not re.fullmatch(r"[A-Za-z0-9_.-]{1,128}", key) for key in opts.allow
    ):
        raise Refused("Specify exact tool names with --allow")
    if opts.call is not None:
        if opts.call != opts.grant or opts.call not in opts.allow:
            raise Refused("Call needs matching --allow and --grant")
    elif opts.grant is not None or opts.input is not None:
        raise Refused("Unexpected grant or input during discovery")
    if not 0 < opts.timeout <= 120:
        raise Refused("Timeout must be in (0, 120] seconds")
    exe = opts.server
    if (not exe.is_absolute() or str(exe).startswith(("//", "\\\\"))
            or (os.name == "nt" and exe.suffix.lower() != ".exe")
            or not exe.is_file() or not os.access(exe, os.X_OK)):
        raise Refused("Expected an absolute local executable path")
    data = json.loads(opts.input if opts.input is not None else "{}", object_pairs_hook=unique)
    if not isinstance(data, dict):
        raise Refused("Expected an input object")
    check_size(data)
    params = StdioServerParameters(command=str(exe), args=opts.server_arg)
    async with asyncio.timeout(opts.timeout):
        with open(os.devnull, "w") as stderr:
            async with stdio_client(params, errlog=stderr) as streams:
                async with ClientSession(*streams) as session:
                    return await exchange(session, set(opts.allow), opts.call, data)


def main(argv=None):
    opts = options(argv)
    logging.disable(logging.CRITICAL)
    try:
        print(encode(asyncio.run(run(opts))))
        return 0
    except TimeoutError:
        reason = "MCP timeout"
    except Refused as error:
        reason = str(error)
    except Exception:
        reason = "MCP session, schema or data rejected"
    print(encode({"error": reason}), file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())

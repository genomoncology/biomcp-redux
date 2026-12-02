#!/usr/bin/env bash
set -eu
make fmt plain-cli-build
uv run --no-project --with tiktoken==0.12.0 python - "${CARGO_TARGET_DIR:-target}/debug/biomcp" <<'PY'
import json
import os
import sys
import tempfile
from pathlib import Path

import tiktoken
from scripts.check_front_map import first_read_frames, stdio_replies

binary = Path(sys.argv[1]).resolve()
encode = tiktoken.get_encoding("o200k_base").encode

def dump(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

def size(value):
    text = dump(value)
    return f"{len(text.encode()):,} bytes, {len(encode(text)):,} tokens"

def without(value, key):
    if isinstance(value, dict):
        return {k: without(v, key) for k, v in value.items() if k != key}
    if isinstance(value, list):
        return [without(v, key) for v in value]
    return value

def output_names(value):
    if isinstance(value, dict):
        return {k: output_names(v) for k, v in value.items()
                if k != "type" or value.get("properties")}
    if isinstance(value, list):
        return [output_names(v) for v in value]
    return value

def group_rows(value):
    if isinstance(value, list):
        return [group_rows(v) for v in value]
    if not isinstance(value, dict):
        return value
    fields = value.get("properties")
    result = {k: group_rows(v) for k, v in value.items() if k != "properties"}
    if fields is not None:
        groups = {}
        remaining = {}
        for name, rule in fields.items():
            if set(rule) == {"type"}:
                groups.setdefault(dump(rule), []).append(name)
            else:
                remaining[name] = group_rows(rule)
        patterns = {}
        for rule, names in groups.items():
            if len(names) < 3:
                remaining.update({name: json.loads(rule) for name in names})
            else:
                import re
                patterns["^(?:" + "|".join(map(re.escape, names)) + ")$"] = json.loads(rule)
        if remaining:
            result["properties"] = remaining
        if patterns:
            result["patternProperties"] = patterns
    return result

def replace_output(tools, transform):
    return [{**tool, "outputSchema": transform(tool["outputSchema"])}
            if tool["name"] not in ("biomcp", "search", "fetch") else tool
            for tool in tools]

def strip_tool_output(tools):
    return [without(tool, "outputSchema")
            if tool["name"] not in ("biomcp", "search", "fetch") else tool
            for tool in tools]

def measure_variants(tools):
    for label, variant in [
        ("output fields without leaf types, no input descriptions", without(replace_output(tools, output_names), "description")),
        ("output fields grouped by type", replace_output(tools, group_rows)),
        ("output fields grouped by type, no descriptions or enums", without(without(replace_output(tools, group_rows), "description"), "enum")),
        ("shared tool output only", strip_tool_output(tools)),
        ("shared tool output only, no descriptions", without(strip_tool_output(tools), "description")),
        ("just input keywords and output field names", [
            {"name": tool["name"], "input": {k: sorted(v.get("properties", {}))
             for k, v in tool["inputSchema"].get("properties", {}).items()},
             "output": output_names(tool["outputSchema"])}
            for tool in tools
        ]),
    ]:
        print(f"  {label}: {size(variant)}")

with tempfile.TemporaryDirectory() as temp:
    env = {key: os.environ[key] for key in ("PATH", "TMPDIR") if key in os.environ}
    env.update(HOME=temp, XDG_CONFIG_HOME=temp, XDG_CACHE_HOME=temp)
    frames = first_read_frames()
    config = Path(temp) / "config.json"
    config.write_text(json.dumps({"mcp_typed_definition_bytes": 300000}))
    for label, flags in [
        ("typed", ["--tool-mode", "typed"]),
        ("hosted", ["--hosted", "--tool-mode", "typed"]),
        ("compact", ["--tool-mode", "typed", "--catalog", "compact"]),
        ("single", []),
    ]:
        # Hosted discovery is served over HTTP only.
        if label == "hosted":
            from scripts.check_front_map import hosted_replies
            tools = hosted_replies(binary, ["--offline", "--config", str(config), *flags], env, frames)[2]["result"]["tools"]
        else:
            tools = stdio_replies(binary, ["--config", str(config), *flags], env, frames)[2]["result"]["tools"]
        print(f"{label} {len(tools)} tools: {size(tools)}")
        if label == "typed":
            measure_variants(tools)
            compact = len(encode(dump(tools)))
            for key in ("description", "enum", "outputSchema", "inputSchema"):
                print(f"  Without {key}: {size(without(tools, key))} ({compact - len(encode(dump(without(tools, key)))):,} tokens removed)")
PY

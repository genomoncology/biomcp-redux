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
            compact = len(encode(dump(tools)))
            for key in ("description", "enum", "outputSchema", "inputSchema"):
                print(f"  Without {key}: {size(without(tools, key))} ({compact - len(encode(dump(without(tools, key)))):,} tokens removed)")
PY

"""Exercise the migration examples against a CLI built from the release candidate."""

from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from release.test_wait import machine_wait


def check(binary, home):
    env = {
        "PATH": os.environ["PATH"],
        "HOME": home,
        "XDG_CONFIG_HOME": f"{home}/config",
        "XDG_CACHE_HOME": f"{home}/cache",
        "XDG_DATA_HOME": f"{home}/data",
        "NO_COLOR": "1",
    }
    for name in ("HTTPS_PROXY", "HTTP_PROXY", "https_proxy", "http_proxy", "NO_PROXY", "no_proxy", "SSL_CERT_FILE"):
        if name in os.environ:
            env[name] = os.environ[name]

    def run(*args, code=0, plain=False):
        call = subprocess.run([binary, *args], env=env, capture_output=True, text=True, timeout=machine_wait(90))
        command = "biomcp " + " ".join(args)
        if call.returncode != code:
            reply = json.loads(call.stdout)
            raise AssertionError(f"{command}: exit {call.returncode}, expected {code}; {reply.get('status')}")
        print(f"Verified {command}", flush=True)
        return call.stdout if plain else json.loads(call.stdout)

    version = run("version", "--verbose", plain=True).splitlines()
    assert [line.partition(":")[0] for line in version[1:]] == ["Commit", "Target", "Config", "Cache"]
    names = re.findall(r"^(\d+-[\w-]+): ", run("skill", "list", plain=True), re.MULTILINE)
    assert names
    assert "```sh" in run("skill", names[0], plain=True)
    config = run("mcp-config")
    arguments = config["mcpServers"]["biomcp"]
    assert Path(arguments["command"]).is_absolute() and arguments["args"] == ["serve"]

    messages = [
        {"id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "release-notes", "version": "1"},
        }},
        {"method": "notifications/initialized"},
        {"id": 2, "method": "tools/list"},
    ]
    frames = "".join(json.dumps({"jsonrpc": "2.0", **message}) + "\n" for message in messages)
    for args, expected in (
        ([], {"biomcp", "search", "fetch"}),
        (["--tool-mode", "typed"], {
            "biomcp", "help", "search", "fetch", "saved", "gene", "variant", "disease",
            "drug", "trial", "article", "protein", "pathway", "phenotype", "adverse_event",
            "diagnostic", "cell_line", "study",
        }),
        (["--tool-mode", "typed", "--catalog", "compact"], {"search_tools", "call_tool"}),
    ):
        call = subprocess.run([binary, "serve", *args], input=frames, env=env, check=True,
                              capture_output=True, text=True, timeout=machine_wait(30))
        catalog = next(reply["result"]["tools"] for reply in map(json.loads, call.stdout.splitlines())
                       if reply.get("id") == 2)
        assert expected <= {tool["name"] for tool in catalog}
        print(f"Verified MCP catalog {args or ['default']}", flush=True)

    assert run("schema")["result"]["schemas"]
    health = run("--offline", "health")["result"]
    terms = {row["source"]: row["use"] for row in health["sources"]}
    assert terms["litsense"] == "per-record" and terms["cpic"] == "open" and terms["oncokb"] == "licensed"

    for entity, args in [
        ("adverse-event", ("12345", "drugs", "reactions")),
        ("diagnostic", ("K193238", "summary", "details")),
        ("pgx", ("--gene", "CYP2D6", "guidelines", "recommendations")),
    ]:
        assert run("--offline", "get", entity, *args, code=2)["status"] == "usage"
    assert run("--offline", "get", "gene", "BRAF", "--source", "mygene", code=2)["status"] == "usage"
    assert run("--offline", "search", "variant", "--variant", "NM_000314.8:c.333G>T", code=2)["status"] == "usage"
    assert run("serve", "--hosted", code=2)["error"]["code"] == "usage.arguments"
    unknown = run("discover", code=2)
    print(json.dumps({"error": unknown["error"], "next": unknown.get("next")}), flush=True)

    label_id = "38eea320-7e0c-485a-bc30-98c3c45e2763"

    def labels():
        card = run("get", "drug", label_id, "--source", "openfda-label")
        offered = [action["args"] for action in card.get("next", [])]
        assert offered and all("indications_and_usage" not in args for args in offered)
        headings = run("get", "drug", label_id, "label", "--source", "openfda-label")
        assert "indications_and_usage" in json.dumps(headings["result"])

    def genes():
        batch = run("get", "gene", "BRAF", "NOTAGENE123")
        assert batch["status"] == "complete" and batch["absent"] == ["NOTAGENE123"]
        sections = run("get", "gene", "KRAS", "clingen", "pathways")
        assert {"clingen", "pathways"} <= sections["result"]["items"][0]["sections"].keys()

    def variant():
        reply = run("search", "variant", "--gene", "PTEN", "--coding", "c.333G>T")
        assert reply["status"] in {"complete", "partial"}

    def source_selection():
        reply = run("search", "adverse-event", "MMR", "--source", "vaers", "--limit", "2")
        assert any(row["source"] == "vaers" for row in reply["sources"])

    with ThreadPoolExecutor(max_workers=3) as pool:
        for result in pool.map(lambda witness: witness(), (labels, genes, variant, source_selection)):
            assert result is None


if __name__ == "__main__":
    with TemporaryDirectory(prefix="biomcp-release-note-examples-") as home:
        check(str(Path(sys.argv[1]).resolve()), home)

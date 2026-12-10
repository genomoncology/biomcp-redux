"""Exercise documentation contracts through the checker command."""

import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import check_docs
from check_docs import ENTITY_TOOLS, SHARED_TOOLS, mapping
from check_front_map import catalog_ceiling, check_configuration_catalog, compact_bytes
from configuration_examples import DOCUMENT as MCP_REFERENCE
from parity import LEDGER_END, LEDGER_START, UPGRADE_END, UPGRADE_START, table, upgrade

ROOT = Path(__file__).resolve().parents[1]


def check(root):
    return subprocess.run(
        [sys.executable, str(ROOT / "scripts/check_docs.py"), "--root", str(root)],
        capture_output=True,
        text=True,
        check=False,
    )


def replace_block(text, start, end, generated):
    return text.split(start, 1)[0] + generated + text.split(end, 1)[1]


def registry_length_check(root):
    path = root / "server.json"
    original = path.read_text()
    # Code points, not UTF-16 units or bytes: 50 of each is 100 code points, 150 UTF-16 units, 300 bytes.
    at_limit = "é😀" * 50
    cases = (
        ("description", at_limit, None),
        ("title", at_limit, None),
        ("description", at_limit + "é", "server.json: description is 101 characters"),
        ("title", at_limit + "é", "server.json: title is 101 characters"),
        ("name", "io.github.x/" + "a" * 189, "server.json: name is 201 characters"),
        ("description", "", "server.json: description is 0 characters"),
        ("description", None, "server.json: description must be a string"),
    )
    for field, value, error in cases:
        manifest = json.loads(original)
        if value is None:
            del manifest[field]
        else:
            manifest[field] = value
        path.write_text(json.dumps(manifest))
        result = check(root)
        if error is None:
            assert result.returncode == 0, (field, result.stderr)
        else:
            assert result.returncode == 1 and error in result.stderr, (field, result)
    path.write_text(original)


def drug_help_ceiling_check(root):
    path = root / "tests/cases/drug/help.yaml"
    original = path.read_bytes()
    case = json.loads(original)
    for step in case["steps"]:
        if step.get("run") not in (["help", "search", "drug"], ["help", "get", "drug"]):
            continue
        ceiling = step["max_bytes"]
        for invalid in (9_001, None):
            step["max_bytes"] = invalid
            path.write_text(json.dumps(case))
            result = check(root)
            assert result.returncode == 1 and "ceiling of at most 9,000" in result.stderr, result
        step["max_bytes"] = ceiling
        step["full_output_bytes"] = False
        path.write_text(json.dumps(case))
        result = check(root)
        assert result.returncode == 1 and "full-output max_bytes" in result.stderr, result
        step["full_output_bytes"] = True
    path.write_bytes(original)


def help_report_preserves_cases():
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        path = root / "tests/cases/drug/help.yaml"
        path.parent.mkdir(parents=True)
        original = json.dumps({"steps": [{
            "run": ["help", "get", "drug"],
            "max_bytes": 100,
            "max_tokens": 25,
            "expect": {"/result/description": "Required wording"},
        }]}).encode()
        path.write_bytes(original)
        binary = root / "fake-biomcp"
        binary.write_text(
            "#!/usr/bin/env python3\n"
            "print('{\"result\":{\"commands\":[],\"description\":\"Unexpected wording\"}}')\n"
        )
        binary.chmod(0o755)
        result = subprocess.run(
            [sys.executable, str(ROOT / "scripts/refresh_help_cases.py"), str(binary)],
            cwd=root, capture_output=True, text=True, check=False,
        )
        assert result.returncode == 0, result
        assert path.read_bytes() == original
        assert "bytes  help get drug" in result.stdout, result


FAKE_SERVER = """#!/usr/bin/env python3
import json, sys
ACTIONS = %s
if sys.argv[1] == "sync":
    print(json.dumps({"status": "complete", "result": {"rows": 1}}))
    sys.exit(0)
tools = []
single = "--tool-mode" in sys.argv and sys.argv[sys.argv.index("--tool-mode") + 1] == "single"
for name in (["biomcp", "search", "fetch"] if single else %s):
    schema = {"type": "object", "required": ["action"], "additionalProperties": False,
              "properties": {"action": {"enum": ACTIONS},
                             "get": {"type": "object", "properties": {"id": {"type": ["array", "string"]}}},
                             "search": {"type": "object"}}}
    tools.append({"name": name, "inputSchema": schema, "annotations": {"readOnlyHint": name != "biomcp"}})
for line in sys.stdin:
    message = json.loads(line)
    if message.get("method") == "tools/list":
        result = {"tools": tools}
    elif message.get("method") == "tools/call":
        reply = ({"tools": [{"name": "trial"}]} if message["params"]["name"] == "search_tools"
                 else {"status": "complete", "result": {"items": [{}]}})
        result = {"structuredContent": reply}
    else:
        continue
    print(json.dumps({"jsonrpc": "2.0", "id": message["id"], "result": result}), flush=True)
"""


def tools_check(root, readme, original_readme):
    """A retired tool name, a bad example and a missing example each fail the checker."""
    notes = root / "release/notes.md"
    original_notes = notes.read_text()
    for path, text in ((readme, original_readme), (notes, original_notes)):
        path.write_text(text + "\nCall get_gene for a gene.\n")
        result = check(root)
        assert result.returncode != 0 and "retired tool name get_gene" in result.stderr, result
        path.write_text(text)
    notes.write_text(original_notes.replace("| `search_gene` | `gene` | `search` |\n", "", 1))
    result = check(root)
    assert result.returncode != 0 and "does not list every retired tool name" in result.stderr, result
    notes.write_text(original_notes)
    reference = root / MCP_REFERENCE
    original_reference = reference.read_text()
    example = '`{"action":"get","get":{"id":"BRAF"}}`'
    assert example in original_reference
    reference.write_text(original_reference.replace(example, '`{"action":"get","id":"BRAF"}`', 1))
    result = check(root)
    assert result.returncode != 0 and "not an action with one object" in result.stderr, result
    reference.write_text(original_reference)
    server = root / "fake-biomcp"
    actions = sorted({row[2] for row in mapping(root)} - {"none"})
    server.write_text(FAKE_SERVER % (repr(actions), repr(sorted(ENTITY_TOOLS | SHARED_TOOLS))))
    server.chmod(0o755)
    run = lambda: subprocess.run([sys.executable, str(ROOT / "scripts/check_docs.py"), "--root", str(root), "--executable", str(server)],
                                 capture_output=True, text=True, check=False)
    result = run()
    assert result.returncode == 0, result.stderr
    for filename, tool_name in (("manifest.json", None), ("server.json", None), ("manifest.json", "biomcp"),
                                (".claude-plugin/marketplace.json", "biomcp")):
        path = root / filename
        original = path.read_text()
        package = json.loads(original)
        listed = package.get("tools", package.get("plugins"))
        target = next(tool for tool in listed if tool["name"] == tool_name) if tool_name else package
        target["description"] = "Read-only biomedical evidence retrieval."
        path.write_text(json.dumps(package))
        result = run()
        assert result.returncode != 0 and f"{filename}: read-only description conflicts" in result.stderr, result
        path.write_text(original)
    reference.write_text(original_reference.replace(example, '`{"action":"get","get":{"id":5}}`', 1))
    result = run()
    assert result.returncode != 0 and "fails its schema" in result.stderr, result
    reference.write_text(original_reference.replace(example, '`{"action":"fetch","fetch":{"id":"BRAF"}}`', 1))
    result = run()
    assert result.returncode != 0 and "does not offer" in result.stderr, result
    reference.write_text(original_reference)


def commercial_check(root, readme, original_readme):
    """Commercial setup comes from the named configuration section, not other JSON."""
    config = root / "docs/configuration.md"
    original = config.read_text()
    readme.write_text(original_readme + '\n```json\n{"format": "md"}\n```\n')
    config.write_text('```json\n{"format": "md"}\n```\n\n' + original)
    result = check(root)
    assert result.returncode == 0, result.stderr
    readme.write_text(original_readme)
    config.write_text(original.replace('["noncommercial", "licensed"]', '["noncommercial"]', 1))
    result = check(root)
    assert result.returncode != 0 and "commercial setup differs" in result.stderr, result
    for changed in (
        original.replace("## Local source exclusions", "## Local source choices", 1),
        original.replace('```json\n{"disable_sources": ["noncommercial", "licensed"]}\n```', '', 1),
        original.replace('```json\n{"disable_sources": ["noncommercial", "licensed"]}\n```', '```json\n{invalid}\n```', 1),
    ):
        config.write_text(changed)
        result = check(root)
        assert result.returncode != 0 and "local source exclusions" in result.stderr, result
    config.write_text(original)
    settings = root / "site/src/content/docs/reference/settings.md"
    original_settings = settings.read_text()
    for changed in (
        re.sub(r"(?m)^\| `ncbi_email` \|.*\n", "", original_settings, count=1),
        original_settings.replace("| `format` |", "| `format`, `invented_key` |", 1),
    ):
        settings.write_text(changed)
        result = check(root)
        assert result.returncode != 0 and "configuration keys differ" in result.stderr, result
    settings.write_text(original_settings)


def typed_catalog_ceiling(root):
    reference = root / MCP_REFERENCE
    reference.parent.mkdir(parents=True)
    reference.write_text("## Tool modes\n\n| `trial` | Trial | `search` |\n")
    tool = {"name": "trial", "description": "", "inputSchema": {"properties": {"action": {}, "search": {}}}}
    tools = [tool]
    catalog = {"tools": tools, "_meta": {"biomcp/catalogBudget": {"definitionBytes": 1024}}}
    ceiling = catalog_ceiling(catalog)
    available = 1024 - compact_bytes(tools)
    tool["description"] = "x" * (available - 1)
    check_configuration_catalog(root, tools, compact_bytes(tools), ceiling)
    tool["description"] += "x"
    check_configuration_catalog(root, tools, compact_bytes(tools), ceiling)
    tool["description"] += "x"
    try:
        check_configuration_catalog(root, tools, compact_bytes(tools), ceiling)
    except SystemExit as error:
        assert "1,025 bytes, over the 1,024-byte ceiling" in str(error), error
    else:
        raise AssertionError("an oversized typed catalog passed the docs check")


def main():
    help_report_preserves_cases()
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        for name in (
            "ROADMAP.md",
            "README.md",
            "CHANGELOG.md",
            "skills/SKILL.md",
            "docs/reference/commands.md",
            MCP_REFERENCE,
            "docs/configuration.md",
            "site/src/content/docs/reference/settings.md",
            "docs/upgrade.md",
            "release/notes.md",
            "sdlc/features.md",
            "sdlc/planning/upgrade.md",
            "sdlc/planning/architecture.md",
            "sdlc/planning/parity-0.9.3.json",
            "manifest.json",
            "server.json",
            ".claude-plugin/marketplace.json",
            "crates/biomcp/src/mcp/protocol.rs",
            "crates/biomcp/src/mcp/research.rs",
            "crates/biomcp/src/config/file.rs",
        ):
            target = root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target)
        for name in (
            "sdlc/planning/slices",
            "tests/cases",
            "crates/biomcp/tests/runner",
            "crates/biomcp-types",
            "crates/biomcp-fetch",
            "crates/biomcp-adapters",
        ):
            shutil.copytree(ROOT / name, root / name)
        architecture = root / "sdlc/planning/architecture.md"
        original_architecture = architecture.read_text()
        for name in re.findall(r"Check: `([^`]+)`", original_architecture):
            target = root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target)
        reference = root / "docs/reference/commands.md"
        reference.write_text(reference.read_text().replace("biomcp_help", "help"))  # as 0763's regeneration does
        result = check(root)
        assert result.returncode == 0, result.stderr
        registry_length_check(root)
        drug_help_ceiling_check(root)
        readme = root / "README.md"
        original_readme = readme.read_text()
        readme.write_text(original_readme.replace("get gene KRAS", "get gene INVENTED"))
        result = check(root)
        assert result.returncode != 0 and "README examples differ" in result.stderr, result
        readme.write_text(original_readme)
        architecture.write_text(original_architecture + "\n## Planted rule\n\nCheck: `scripts/missing_check.py`.\n")
        result = check(root)
        assert result.returncode != 0 and "architecture names a missing check file" in result.stderr, result
        architecture.write_text(original_architecture + "\n## Planted rule\n\nA rule without enforcement.\n")
        result = check(root)
        assert result.returncode != 0 and "architecture section lacks a check" in result.stderr, result
        architecture.write_text(original_architecture)
        guide = root / "skills/SKILL.md"
        original_guide = guide.read_bytes()
        guide.write_text(re.sub(r"```sh\n.*?```", "```sh\nbiomcp get trial NCT00000000\n```",
                                original_guide.decode(), flags=re.S))
        result = check(root)
        assert result.returncode != 0 and "agent skill example has no successful replay case" in result.stderr, result
        guide.write_bytes(b"x" * 4_600)
        assert check(root).returncode == 0
        guide.write_bytes(b"x" * 4_601)
        result = check(root)
        assert result.returncode != 0 and "agent skill exceeds 4,600 bytes" in result.stderr, result
        guide.write_bytes(original_guide)
        roadmap = root / "ROADMAP.md"
        original = roadmap.read_text()
        roadmap.write_text(
            original.replace("| Ported or renamed |", "| Invented outcome |", 1)
        )
        result = check(root)
        assert result.returncode != 0 and "parity table differs" in result.stderr, (
            result
        )
        roadmap.write_text(original)
        accounting = root / "sdlc/planning/slices/cross-cutting.md"
        original_accounting = accounting.read_text()
        note = root / "sdlc/planning/upgrade.md"
        original_note = note.read_text()
        for outcome in ("Deferred by ruling", "Dropped by ruling"):
            accounting.write_text(original_accounting.replace(
                "| `health` | Ported or renamed |", f"| `health` | {outcome} |", 1
            ))
            roadmap.write_text(replace_block(original, LEDGER_START, LEDGER_END, table(root)))
            note.write_text(replace_block(original_note, UPGRADE_START, UPGRADE_END, upgrade(root)))
            result = check(root)
            assert result.returncode != 0 and "appears in command reference" in result.stderr, result
        accounting.write_text(original_accounting)
        roadmap.write_text(original)
        note.write_text(original_note)
        note = root / "sdlc/planning/upgrade.md"
        original_note = note.read_text()
        note.write_text(
            original_note.replace("`gene definition`", "`gene invented`", 1)
        )
        result = check(root)
        assert result.returncode != 0 and "upgrade commands differ" in result.stderr, (
            result
        )
        note.write_text(original_note)
        slice_path = root / "sdlc/planning/slices/gene.md"
        original_slice = slice_path.read_text()
        slice_path.write_text(
            original_slice.replace(
                "Section 1 replaces this leaf", "Section 1 removes this leaf", 1
            )
        )
        result = check(root)
        assert result.returncode != 0 and "upgrade commands differ" in result.stderr, (
            result
        )
        slice_path.write_text(original_slice)
        for changed, expected in (
            (
                original_slice.replace(
                    "`search gene` | Ported", "`search invented` | Ported", 1
                ),
                "unknown inventory leaf",
            ),
            (
                original_slice.replace(
                    "| `search gene` | Ported or renamed | `--type`",
                    "| `search gene` | Ported or renamed | `--invented`",
                    1,
                ),
                "unknown option",
            ),
            (
                "\n".join(
                    line
                    for line in original_slice.split("\n")
                    if not line.startswith("| `gene definition` |")
                ),
                "parity table differs",
            ),
        ):
            assert changed != original_slice, expected
            slice_path.write_text(changed)
            result = check(root)
            assert result.returncode != 0 and expected in result.stderr, result
        slice_path.write_text(original_slice)
        features = root / "sdlc/features.md"
        original_features = features.read_text()
        features.write_text(
            original_features
            + "\nmissing: A caller sees a result. Cases: `tests/cases/missing/*.yaml`.\n"
        )
        result = check(root)
        assert result.returncode != 0 and "invalid or duplicate feature line" in result.stderr, result
        features.write_text(original_features)
        folder = "work" + "space"  # split so this file passes the check it tests
        for planted in (f"cd ~/{folder}/biomcp\n", f"cp $HOME/{folder}/t/x .\n"):
            readme.write_text(original_readme + planted)
            result = check(root)
            assert result.returncode != 0 and "README.md:" in result.stderr and "workspace path" in result.stderr, result
        readme.write_text(original_readme)
        record = root / "sdlc/planning/upgrade.md"
        original_record = record.read_text()
        record.write_text(original_record + f"Evidence at ~/{folder}/data/x.\n")
        result = check(root)
        assert result.returncode != 0 and "sdlc/planning/upgrade.md:" in result.stderr, result
        # A made-up machine name joins the hashed set, so this test names no real machine. It is
        # split because the checker also reads this file.
        machine = "planted" + "host"
        check_docs.INTERNAL_WORDS.add(check_docs.digest(machine))
        record.write_text(original_record + f"Ran on {machine}.\n")
        try:
            check_docs.internal_names(root)
            raise AssertionError("a machine name in sdlc/ passed the internal-word check")
        except ValueError as error:
            assert str(error).startswith("sdlc/planning/upgrade.md:"), error
        record.write_text(original_record)
        check_docs.internal_names(root)
        check_docs.INTERNAL_WORDS.discard(check_docs.digest(machine))
        readme.write_text(original_readme + "See https://example.org/home/about and /home/runner/work.\n")
        assert check(root).returncode == 0, check(root).stderr
        readme.write_text(original_readme)
        # An NCIt example without its disease fails; with it, it passes (1007).
        cautions = root / "docs/cautions.md"
        cautions.write_text("NCI needs NCIt codes such as C3224.\n")
        result = check(root)
        assert result.returncode != 0 and "docs/cautions.md:1: NCIt example C3224" in result.stderr, result
        cautions.write_text("Use --condition-id NCIT:C3224 (melanoma), or MedGen:C2676676.\n")
        assert check(root).returncode == 0, check(root).stderr
        cautions.write_text("NCI needs NCIt codes such as C9120 (pancreatic ductal adenocarcinoma).\n")
        result = check(root)
        assert result.returncode != 0 and "NCIt example C9120" in result.stderr, result
        cautions.unlink()
        schema = root / "crates/biomcp-types/schemas/option-message-test.json"
        schema.parent.mkdir(parents=True, exist_ok=True)
        schema.write_text('{\n  "pattern": "^Use NCIT:C3224$"\n}\n')
        result = check(root)
        assert result.returncode != 0 and "option-message-test.json:2: NCIt example C3224" in result.stderr, result
        schema.write_text(json.dumps({"pattern": r"^Use NCIT:C3224 \(melanoma\)$"}, indent=2))
        assert check(root).returncode == 0, check(root).stderr
        schema.unlink()
        commercial_check(root, readme, original_readme)
        tools_check(root, readme, original_readme)
        typed_catalog_ceiling(root / "catalog-check")
        manifest = root / "manifest.json"
        original_manifest = manifest.read_text()
        assert '"name": "fetch"' in original_manifest
        manifest.write_text(original_manifest.replace('"name": "fetch"', '"name": "fetch_record"', 1))
        result = check(root)
        assert result.returncode != 0 and "desktop manifest tools differ" in result.stderr, result
        manifest.write_text(original_manifest)
    print(
        "Documentation contracts reject missing architecture checks, phantom leaves, unknown options, missing leaf accounting, drift, invalid feature declarations, a wrong desktop manifest tool name, internal workspace paths, machine names in sdlc records and NCIt examples without their disease"
    )


if __name__ == "__main__":
    main()

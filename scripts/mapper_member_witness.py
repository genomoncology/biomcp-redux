"""Replay response edits from the answer correctness analysis against a built CLI."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import xml.etree.ElementTree as ET

HGVS = "NM_004333.4:c.1799T>A"
REPLIES = Path("tests/replies")


def edit(root, source, change, match=lambda value: True):
    for path in root.glob(f"{source}/*.json"):
        reply = json.loads(path.read_text())
        body = reply["exchanges"][0]["body"]["value"]
        if match(body):
            change(body)
            path.write_text(json.dumps(reply))
            return
    raise ValueError(f"Missing {source} reply to mutate")


def hpa(body):
    body["RNA tissue specific nTPM"] = {"kept": "7.1", "bad": {"invalid": True}}


def duplicate(body):
    groups = body["data"]["variant"]["exome"]["populations"]
    groups.append(groups[0])


def contexts(body):
    target = next(row for row in body["data"]
                  if (row.get("citedPaper", {}).get("externalIds") or {}).get("PubMed") == "17611497")
    target["contexts"][2] = 42


def run(binary, args, home):
    home.mkdir()
    env = {"PATH": os.environ["PATH"], "HOME": str(home),
           "XDG_CONFIG_HOME": str(home / "config"), "XDG_CACHE_HOME": str(home / "cache")}
    completed = subprocess.run([binary, *args], env=env, capture_output=True, check=False)
    return json.loads(completed.stdout)


def pubmed(binary, folder):
    url = ("https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi"
           "?db=pubmed&retmode=xml&id=43035845")
    try:
        with urllib.request.urlopen(url, timeout=10) as response:
            xml = ET.fromstring(response.read())
        links = [(row.get("RefType"), row.findtext("PMID"))
                 for row in xml.findall(".//CommentsCorrections")]
        reply = run(binary, ["get", "article", "43035845"],
                    folder / "pubmed-home")
        def find_corrections(value):
            if isinstance(value, dict):
                return [link for key, child in value.items()
                        for link in ([child] if key == "corrections" else find_corrections(child))]
            if isinstance(value, list):
                return [link for child in value for link in find_corrections(child)]
            return []
        print("PubMed", links, reply["status"], find_corrections(reply), flush=True)
        return (("ErratumFor", "40635220") in links and reply["status"] == "complete"
                and not find_corrections(reply))
    except (OSError, ValueError):
        print("PubMed live witness unavailable", flush=True)
        return False


def main(binary):
    fixtures = [
        ("gene/expression", "hpa", hpa, lambda v: isinstance(v, dict) and v["Gene"] == "CLDN18",
         [["get", "gene", "CLDN18", "expression"]]),
        ("variant/normalization/mutalyzer", "mutalyzer",
         lambda v: v["equivalent_descriptions"]["g"].append({"description": 42}), bool,
         [["variant", "normalize", "--source", "mutalyzer", "--hgvs", HGVS]]),
        ("variant-population/main", "gnomad", duplicate, bool,
         [["variant", "population", "CA123643", "--detail"],
          ["get", "variant", "CA123643", "population"]]),
        ("variant/normalization/variantvalidator", "variantvalidator",
         lambda v: v["z"].update(submitted_variant="other"), bool,
         [["variant", "normalize", "--source", "variantvalidator", "--build", "GRCh38", "--hgvs", HGVS]]),
        ("phenotype/ancestors", "ols",
         lambda v: v["elements"][0]["directAncestor"].__setitem__(3, 42), bool,
         [["get", "phenotype", "HP:0012469", "ancestors"]]),
        ("article/evidence/source", "semantic-scholar", contexts, bool,
         [["article", "citation-evidence", "33123537", "17611497"]]),
    ]
    with tempfile.TemporaryDirectory() as scratch:
        folder = Path(scratch)
        old = True
        for i, (fixture, source, change, match, commands) in enumerate(fixtures):
            replay = folder / str(i)
            shutil.copytree(REPLIES / fixture, replay)
            edit(replay, source, change, match)
            for j, args in enumerate(commands):
                reply = run(binary, ["--replay", str(replay), *args], folder / f"{i}-{j}")
                result = reply.get("result", {})
                count = reply.get("page", {}).get("total")
                if source in ("mutalyzer", "variantvalidator"):
                    count = result["results"][0]["total_mappings"]
                if source == "semantic-scholar":
                    count = result["semantic_scholar"]["data"]["contexts"]["total"]
                if source == "hpa":
                    count = len(result["items"][0]["sections"]["expression"]["data"]["rna_tissue_ntpm"])
                print(source, " ".join(args), reply["status"], count,
                      [p["field"] for p in reply.get("problems", [])], flush=True)
                old &= reply["status"] == "complete"
        live = pubmed(binary, folder)
        if old and live:
            print("All original replies reproduced; regression expectations fail.", flush=True)
        return 1 if old else 0


if __name__ == "__main__":
    if sys.argv[2:] == ["pubmed"]:
        with tempfile.TemporaryDirectory() as scratch:
            sys.exit(1 if pubmed(sys.argv[1], Path(scratch)) else 2)
    sys.exit(main(sys.argv[1]))

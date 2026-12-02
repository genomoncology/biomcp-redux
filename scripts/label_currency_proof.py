"""Capture real label replay exchanges and exercise the live label currency contract."""
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import time
from urllib.error import HTTPError
from urllib.parse import quote, urlencode
from urllib.request import urlopen

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from release.test_wait import machine_wait

CURRENT = "16edd46e-28b8-f06d-e063-6394a90ae31b"
ARCHIVED = "f1a91500-a944-4cb8-b4a8-ae278bcf728d"
DAILYMED = "https://dailymed.nlm.nih.gov/dailymed/services/v2/spls.json"
OPENFDA = "https://api.fda.gov/drug/label.json"


def capture(output):
    folder = pathlib.Path(output) / "openfda-label"
    folder.mkdir(parents=True, exist_ok=False)

    def record(base, params):
        url = f"{base}?{urlencode(params, quote_via=quote)}"
        started = time.monotonic()
        try:
            response = urlopen(url, timeout=machine_wait(30))
        except HTTPError as error:
            response = error
        with response:
            raw = response.read()
            status = response.status
            content_type = response.headers.get("Content-Type")
        key = hashlib.sha256(b"GET\0" + url.encode()).hexdigest()
        body = key + "-0.bin"
        (folder / body).write_bytes(raw)
        exchange = {
            "fetched": int(time.time()),
            "status": status,
            "content_type": content_type,
            "delay_ms": int((time.monotonic() - started) * 1000),
            "retry_after_ms": None,
            "body": {"kind": "sidecar", "value": body},
        }
        (folder / f"{key}.json").write_text(
            json.dumps(dict(method="GET", source="openfda-label", url=url,
                            exchanges=[exchange]), indent=2) + "\n")
        if status not in (200, 404):
            raise RuntimeError(f"{base} returned HTTP {status}")
        value = json.loads(raw)
        rows = value.get("data", value.get("results", []))
        print(url, status, [(r.get("setid", r.get("set_id")),
                              r.get("spl_version", r.get("version")),
                              bool(r.get("openfda"))) for r in rows])
        return rows

    def labels(selector, limit):
        return record(OPENFDA, dict(search=selector, limit=limit, sort="effective_time:desc"))

    def named(name, suffix=""):
        return f'openfda.brand_name{suffix}:"{name}" OR openfda.generic_name{suffix}:"{name}"'

    if folder.parent.name.startswith("biomcp-dailymed-filters"):
        current = "3aef8dbc-34d0-4150-89f0-3b16cf0fbfdb"
        other = "097d166f-b73b-41d3-9b37-7653cd2a0c41"
        for selectors in [
            [("setid", current), ("setid", other)],
            [("drug_name", "INLEXZO"), ("drug_name", "KEYTRUDA QLEX")],
            {"drug_name": "INLEXZO,KEYTRUDA QLEX"},
            {"drug_name": "INLEXZO OR KEYTRUDA QLEX"},
            {"drug_name": "INLEXZO"},
            {"drug_name": "KEYTRUDA QLEX"},
            {"drug_name": "Cladribine"},
        ]:
            record(DAILYMED, selectors)
        return

    if folder.parent.name.startswith("biomcp-dailymed-batch"):
        names = ["INLEXZO", "KEYTRUDA QLEX", "KEYTRUDA", "Unituxin", "Cladribine",
                 "Cysview", "Mavenclad", "ADSTILADRIN", "TICE BCG"]
        terms = " OR ".join(f'NAME:("{name}")' for name in names)
        url = "https://dailymed.nlm.nih.gov/dailymed/search.cfm?" + urlencode(
            {"adv": "1", "query": terms}, quote_via=quote)
        with urlopen(url, timeout=machine_wait(30)) as response:
            raw = response.read()
            (folder / "search.html").write_bytes(raw)
        import re
        print("body bytes", len(raw))
        print("totals", re.findall(r"\b\d+ results?\b", raw.decode())[:12])
        print("ids", sorted(set(re.findall(rb"setid=([a-f0-9-]{36})", raw, re.I))))
        return

    if folder.parent.name.startswith("biomcp-gavreto-page"):
        labels(" OR ".join(named(name, ".exact") for name in ("GAVRETO", "Gavreto", "gavreto")), 10)
        labels(named("Gavreto"), 10)
        records = labels('indications_and_usage:"Gavreto"', 10)
        labels('"Gavreto"', 10)
        for row in records:
            print(row["set_id"], str(row.get("openfda"))[:300], str(row.get("spl_product_data_elements"))[:170])
        record(DAILYMED, {"drug_name": "Gavreto"})
        record(DAILYMED, {"setid": CURRENT + "," + "9333c79b-d487-4538-a9f0-71b91a02b287"})
        return

    labels(named("Gavreto"), 50)
    labels(named("Exkivity"), 50)
    labels('openfda.application_number.exact:"NDA213721"', 50)
    sets = {CURRENT, ARCHIVED}
    labels(" OR ".join(named(name, ".exact") for name in ("EXKIVITY", "Exkivity", "exkivity")), 10)
    labels(named("Exkivity"), 10)
    rows = labels('indications_and_usage:"Exkivity"', 10)
    if not rows:
        rows = labels('"Exkivity"', 10)
    sets.update(row["set_id"] for row in rows)
    for set_id in sorted(sets):
        if not labels(f'openfda.spl_set_id:"{set_id}"', 1):
            labels(f'set_id:"{set_id}"', 1)
        record(DAILYMED, {"setid": set_id})
    record(DAILYMED, {"drug_name": "Gavreto"})
    record(DAILYMED, {"drug_name": "Exkivity"})
    record(DAILYMED, {"application_number": "NDA213721"})


def live(history_recording=None):
    subprocess.run(["cargo", "build", "--locked", "-q", "-p", "biomcp"], check=True)
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    binary = (target / "debug/biomcp").resolve()
    scratch = pathlib.Path(os.environ["TMPDIR"])
    env = {**os.environ, **{
        "XDG_CONFIG_HOME": str(scratch / "config"),
        "XDG_CACHE_HOME": str(scratch / "cache"),
        "XDG_DATA_HOME": str(scratch / "data"),
    }}
    env.pop("OPENFDA_API_KEY", None)
    heading = ["--label-section", "indications_and_usage"]

    def run(*args):
        result = subprocess.run([str(binary), *args], env=env, capture_output=True, timeout=machine_wait(90))
        try:
            reply = json.loads(result.stdout)
        except ValueError:
            raise RuntimeError(f"{args}: no JSON reply (exit {result.returncode})") from None
        notices = [notice.get("message", "") for source in reply.get("sources", [])
                   for notice in source.get("notices", [])]
        result = reply.get("result", {})
        print(args, reply.get("status"), result.get("identity", {}).get("id"),
              (result.get("first") or {}).get("approved"), notices, flush=True)
        return reply, " ".join(notices)

    history = ["get", "drug", "NDA213721", "label-history", *heading, "--source", "drugsfda"]
    if history_recording and pathlib.Path(history_recording).name.startswith("biomcp-gavreto-plain"):
        started = time.monotonic()
        reply, _ = run("--record", history_recording, "search", "drug", "Gavreto",
                       "--source", "openfda-label", "--limit", "10")
        print("page", reply.get("page"), "items",
              [(r["id"], r.get("name"), r.get("application_numbers"))
               for r in reply.get("result", {}).get("items", [])],
              "seconds", round(time.monotonic() - started, 2), flush=True)
        if not history_recording.endswith("-a"):
            assert reply["page"]["returned"] == 10
            messages = [notice["message"] for source in reply["sources"]
                        for notice in source.get("notices", []) if "message" in notice]
            assert not any("wasn't checked" in message for message in messages)
            marked = " ".join(message for message in messages if "sets as current:" in message)
            assert all(row["id"] in marked for row in reply["result"]["items"])
            calls = sum("dailymed.nlm.nih.gov/dailymed/services/" in json.loads(record.read_text())["url"]
                        for record in pathlib.Path(history_recording).glob("openfda-label/*.json"))
            print("DailyMed lookups for the page:", calls, flush=True)
            assert calls < 10
        return

    if history_recording:
        reply, _ = run("--record", history_recording, *history, "--find", "medullary thyroid")
        assert reply["result"]["first"]["approved"] == "2020-12-01"
        return

    for name in ["Gavreto", "NDA213721", CURRENT]:
        reply, notices = run("get", "drug", name, "label", *heading)
        identity = reply["result"]["identity"]
        assert reply["status"] == "complete" and identity["id"] == CURRENT
        assert "does not list" not in notices and "wasn't checked" not in notices
        if name == "NDA213721":
            assert "NDA213721" in identity["application_numbers"]
        if identity["version"] == "8":
            assert "supplies version 8" in notices and "lists version 9" in notices

    reply, _ = run("get", "drug", "Exkivity", "label", *heading)
    assert reply["status"] == "absent"
    reply, notices = run("get", "drug", ARCHIVED, "label", *heading)
    assert reply["result"]["identity"]["id"] == ARCHIVED and "does not list this set" in notices
    reply, notices = run("search", "drug", "Exkivity", "--exact-term", "--source", "openfda-label")
    assert ARCHIVED in [item["id"] for item in reply["result"]["items"]]
    assert ARCHIVED in notices and "does not list" in notices

    reply, _ = run(*history, "--find", "lung cancer")
    assert reply["result"]["first"]["submission"] == "ORIG 1"
    reply, _ = run(*history, "--find", "medullary thyroid", "--every-version")
    assert reply["result"]["first"]["approved"] == "2020-12-01"

    reply, _ = run("search", "drug", "--source", "fda-withdrawn-approvals", "--limit", "2")
    assert reply["status"] == "complete" and reply["page"]["returned"] == 2
    assert any(step["kind"] == "page" for step in reply["next"])
    reply, _ = run("search", "drug", "--source", "fda-withdrawn-approvals", "--firm", "test")
    assert reply["error"]["valid_values"] == ["--source", "query", "--limit", "--offset"]

    env.update(https_proxy="http://127.0.0.1:9", no_proxy="api.fda.gov",
               XDG_CACHE_HOME=str(scratch / "isolated-cache"))
    reply, notices = run("get", "drug", CURRENT, "label", *heading)
    assert reply["result"]["identity"]["id"] == CURRENT
    assert "wasn't checked" in notices and "does not list" not in notices


def focused():
    subprocess.run(["make", "fmt", "test-wait-check", "ratchets"], check=True)
    subprocess.run(["cargo", "clippy", "--locked", "-p", "biomcp", "-p", "biomcp-adapters",
                    "-p", "biomcp-query", "-p", "biomcp-types", "--lib", "--bins", "--",
                    "-D", "warnings"], check=True)
    subprocess.run(["cargo", "test", "--locked", "-p", "biomcp", "--test", "cases",
                    "/drug/", "--", "--nocapture"], check=True)


if __name__ == "__main__":
    if sys.argv[1] == "live":
        live()
    elif sys.argv[1] == "history":
        live(sys.argv[2])
    elif sys.argv[1] == "focused":
        focused()
    else:
        capture(sys.argv[1])

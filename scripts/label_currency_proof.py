"""Capture real label replay exchanges and exercise the live label currency contract."""
import hashlib
import json
import pathlib
import sys
import time
from urllib.error import HTTPError
from urllib.parse import quote, urlencode
from urllib.request import urlopen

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
            response = urlopen(url, timeout=30)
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


if __name__ == "__main__":
    capture(sys.argv[1])

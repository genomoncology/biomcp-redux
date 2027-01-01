"""Show which cBioPortal studies nobody has read the terms of yet.

Usage: python3 scripts/cbioportal_studies.py [--catalog FILE] [--read-on DATE [--unread ID ...]]

Prints the studies that carry a wording BioMCP already holds back, then every study that isn't on
the list of read studies: its name, ID, import date and whole description, to be read.
It judges no wording. In restricted mode BioMCP leaves out each study that isn't on the list.

After reading them, --read-on writes the list again from the catalog, with that day. Name with
--unread each study that nobody read. A study that commercial use may not see also needs its row
in commercial-restrictions.tsv, with the reason and the exact wording.
"""

import argparse
import datetime
import hashlib
import json
from pathlib import Path
import sys
import urllib.request

URL = "https://www.cbioportal.org/api/studies?projection=DETAILED"
FOLDER = Path(__file__).resolve().parents[1] / "crates/biomcp-adapters/src/cbioportal"
READ = FOLDER / "commercial-read.txt"
RESTRICTIONS = FOLDER / "commercial-restrictions.tsv"


def report(studies, read, restrictions):
    """The lines to print, from the catalog, the read IDs and the held-back rows."""
    wordings = {row[2] for row in restrictions}
    listed = {row[0] for row in restrictions}
    found = {study["studyId"] for study in studies
             if any(wording in study["description"] for wording in wordings)}
    lines = [f"{len(studies)} studies; {len(found)} carry a wording that is held back, "
             f"{len(found & listed)} of the {len(listed)} on the list"]
    lines += [f"on the list, but the wording is gone: {name}" for name in sorted(listed - found)]
    lines += [f"carries a wording, but isn't on the list: {name}" for name in sorted(found - listed)]
    new = [study for study in studies if study["studyId"] not in read]
    lines.append(f"{len(new)} not read yet")
    for study in sorted(new, key=lambda study: study["studyId"]):
        lines += ["", study["name"], f"{study['studyId']}, imported {study['importDate']}",
                  study["description"]]
    return lines


def read_list(studies, day, unread, digest):
    """The text of the list of read studies."""
    ids = {study["studyId"] for study in studies}
    if missing := set(unread) - ids:
        raise ValueError(f"not in the catalog: {', '.join(sorted(missing))}")
    kept = sorted(ids - set(unread))
    head = [f"# {len(kept)} cBioPortal studies whose descriptions were read, the last on {day}.",
            f"# Source: {URL}",
            "# About this list: docs/cbioportal-study-terms.md",
            f"# Written by scripts/cbioportal_studies.py from the reply with SHA-256 {digest}"]
    if unread:
        head.append(f"# Not read: {', '.join(sorted(unread))}")
    return "\n".join(head + kept) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--catalog", type=Path, help="a saved reply; without it the script asks cBioPortal")
    parser.add_argument("--read-on", type=datetime.date.fromisoformat, metavar="DATE")
    parser.add_argument("--unread", nargs="+", default=[], metavar="ID")
    args = parser.parse_args()
    if args.unread and not args.read_on:
        parser.error("--unread needs --read-on")
    if args.catalog:
        body = args.catalog.read_bytes()
    else:
        with urllib.request.urlopen(URL, timeout=60) as reply:
            body = reply.read()
    studies = json.loads(body)
    if not studies:
        sys.exit("the catalog holds no study")
    if args.read_on:
        text = read_list(studies, args.read_on, args.unread, hashlib.sha256(body).hexdigest())
        READ.write_text(text, encoding="utf-8")
    read = {line for line in READ.read_text(encoding="utf-8").splitlines() if not line.startswith("#")}
    rows = [line.split("\t") for line in RESTRICTIONS.read_text(encoding="utf-8").splitlines()]
    print("\n".join(report(studies, read, rows)))


if __name__ == "__main__":
    main()

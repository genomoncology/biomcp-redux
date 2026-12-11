# 1483 — Ratchet list edits run the ratchets, not every check

Status: OPEN.

## Outcome

A change to a ratchet's own list files (for example `crates/biomcp/tests/ratchets/content_types/wrappers.txt` or a family's pending list) runs the ratchets and the checks of the code paths the change also touches, not every check and every case.

## Why

The first landing after 1481 (1479, gate m5:759) still selected everything (`check-paths ... checks=all cases=all`). Of its 15 paths, the only one that no rule narrows is `crates/biomcp/tests/ratchets/content_types/wrappers.txt`, which many family and adapter tickets edit by a line. That one line cost the full script tests (690 s), release tests (153 s) and all 1,793 cases (887 s).

## Starts from

`scripts/check-paths.json` and `scripts/check_paths.py` (1453, 1481). Map `crates/biomcp/tests/ratchets/**` list files to the stage that runs the ratchets. A change to the ratchet's Rust code stays as it is mapped today.

## Keeps

The ratchet still runs on every such change. An unmapped path still runs everything. The backstop is unchanged.

## Proof

A `scripts/test_check_paths.py` case: 1479's 15 paths select only the FAERS-related case folders, the ratchets, and the docs and site checks.

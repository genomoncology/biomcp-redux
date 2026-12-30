# 1696 — A rehearsal reports a differing install script and goes on

Status: WITHDRAWN.

Reason: Taken into 1713: the same workflow file and rehearsal

Milestone: 1.0.4

## Outcome

A rehearsal runs to its end when the release's install script differs from the one biomcp.org serves, and says that they differ. A real release still refuses.

## Why

biomcp.org serves the install script of the version that is live. Between a change of the script and the website's next update the two differ, and that is right. The rehearsal of December 16, 2026 (run 49714077651) stopped at "Compare the public installer with the staged bytes" in the job `staged-payload`, so the jobs behind it never ran.

## Starts from

`.github/workflows/release.yml`, the last step of `staged-payload`, and `release/check_installer.py`.

## Change

- On a dispatch with `rehearsal=true` a difference is a warning in the run's summary, with both SHA-256 sums and the sentence that the website must serve this file before the tag.
- On a tag push nothing changes: a difference stops the release before any channel publishes.
- A site that can't be reached is told apart from a difference. In a rehearsal it warns too.
- `docs/development.md` says this under "Publish an approved release".

## Keeps

The comparison with the locally served installer, in both kinds of run.

## Proof

- The contract test of the workflow (`release/test_workflow_contracts.py`) fails if the tag path only warns.
- `check_installer.py` with a differing file: exit 1 by default, exit 0 with a warning when asked to report only.

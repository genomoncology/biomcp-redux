# 1482 — Checks pass when the checkout sits under a hidden folder

Status: OPEN.

## Outcome

The core check and the full case suite pass on a build host whose checkout sits under a folder whose name starts with a dot, as both Linux overflow hosts' job checkouts do. Saves the tests ask for are accepted or refused for a reason that does not depend on where the checkout lives.

## Why

The fast check for 1480 on a Linux overflow host (job 422) failed in save and hosted-document trials: `mcp-hosted/local-stdio/article-text`, `article-supplement`, `trial-document`, `article-pdf`, `mcp-hosted/http/article-text`, `article-pdf/pdf/atomic-explicit-saves`, and YAML cases including `article-pdf/article/pdf/closed.yaml`, `pmc-landing.yaml`, `study/files-404.yaml`, `study/examples.yaml`, `trial/flow-baseline.yaml` and `variant/filters/condition.yaml`. The hosted trials get `{"status":"usage","error":{"option":"--save","code":"usage.arguments"}}` where they expect a saved reply. The 1480 developer reports the same failures on main on that host (job 409) and traces them to MCP saves refused under a dotted checkout path. The checks and gates were moved back to the Mac build host (sdlc/relay.json) until this is fixed, which keeps the overloaded Mac as the only host for checks.

## Starts from

Reproduce on main in one focused job on a Linux overflow host. Confirm the cause for each failing test (the save-path rule in the product, the test harness's choice of save folder, or something else) and list any failure with a different cause. If the product refuses saves under any hidden folder, decide from the rule's own reason whether it should look only at the part of the path the user chose, not the parent folders. If it is the harness, put the tests' save folders where the product's rule allows.

## Keeps

The product's protections against saving to unsafe places stay as strong for users. No test is skipped on Linux.

## Proof

All the listed tests pass in a focused job on a Linux overflow host. Once they do, restore the overflow hosts to the check's and gate's machine lists in sdlc/relay.json, using aliases only.

# 1282 — no-fresh-step-for-permanent-reasons

Status: OPEN.

Milestone: 10

## Outcome

No next step offers `--fresh` (or any retry) after a source reason that a retry cannot change, such as `not-found`, an out-of-scope refusal or a malformed request; `--fresh` stays for reasons a retry can change (timeouts, rate limits, unavailable, stale).

## Why

Finding F18's common rule and design step 9 of `sdlc/planning/source-design.md`; ruled in [fix every review finding](../decisions/2026-11-30-fix-every-review-finding.md).

## Evidence

- F18: most of 14 sources' "nothing" or "not this one" replies offer a `--fresh` retry that cannot succeed (ClinVar, InterPro, Complex Portal, STRING, MyChem.info, GWAS Catalog, ClinPGx, iCite, WHO prequalification).
- `biomcp get phenotype HP:0000057` is `failed` `bad-reply` and its `--fresh` step repeats the failure (j50379).
- Build the rule once where next steps are assembled, keyed on the source reason, so the per-source tickets 1283 to 1288 only map reasons.

## Proof

- Proof: A case-runner check that fails when a reply offers `--fresh` beside a reason on the permanent list, run over every recorded case; cases for one permanent and one transient reason.

## Starts from

- Starts from: the next-step builders in `crates/biomcp-query/src/` and the reason enum in `crates/biomcp-types/src/`.

## Keeps

- Keeps: `--fresh` for transient reasons.

## Defers

- Defers: nothing.

## Changes

- Changes: next-step assembly, `crates/biomcp/tests/runner/`.

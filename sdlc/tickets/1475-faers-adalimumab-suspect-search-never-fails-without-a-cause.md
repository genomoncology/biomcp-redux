# 1475 — FAERS adalimumab suspect search never fails without a cause

Status: OPEN.

## Outcome

An undated FAERS suspect-role search for adalimumab (`biomcp search adverse-event adalimumab --drug-role suspect`) returns reports or a clear, actionable problem, never a bare `failed` status with no count, no problem and no next step.

## Why

The 1472 reviewer's live job (m5:660, on 1472's tip 329714d) ran the same suspect-role search for several large drugs. Dupilumab, semaglutide, vemurafenib and pembrolizumab completed or advised a working window; adalimumab came back `status failed count None` with only the one-query notice, no problem entry and no next step. The failure happens before 1472's window code runs, so it predates 1472.

## Starts from

Reproduce in one focused job on main: the command above with `--json`, printing the full reply including problems. Find where the FAERS adapter turns the upstream response into `failed` without a problem (likely an upstream error, timeout or oversize body on a drug with very many reports and brand names). A failure must name its cause and the next step, as the other source failures do.

## Keeps

Errors stay distinct from empty results. No check, limit or timeout is loosened to make the case pass.

## Proof

A live case for the adalimumab suspect-role search that fails on main (bare failure) and passes on the branch (reports, an advised window, or a named problem with a next step).

# 1472 — FAERS suspect-role search advises a date window that works

Status: OPEN.

## Outcome

An undated FAERS adverse-event search with `--drug-role suspect` either answers completely or tells the caller the smallest date range that will work (for example a quarter or a year, measured from the candidate count), never a one-day window when a much wider one would do.

## Why

Found in family A's work (ticket 1443 notes): openFDA cannot require the suspect role and the drug name on the same drug entry, so BioMCP checks each candidate report itself and refuses above 100 candidates (vemurafenib 12,042, pembrolizumab 108,984). The reply then suggests narrowing to a single day, though a quarter works for many drugs. Advice that sends an agent through hundreds of one-day searches is a wrong answer in practice.

## Starts from

- Starts from: the FAERS adapter's suspect-role check and its refusal message; openFDA's count endpoint (one count request by receive date can size the window); the 1443 ticket notes.

## Keeps

- Keeps: the 100-candidate check and its deadline; dated searches unchanged; the reply stays partial when it cannot finish.

## Proof

- Proof: saved-reply cases for vemurafenib and pembrolizumab whose advice names a window that, when used, completes (fails on main); the fast check.

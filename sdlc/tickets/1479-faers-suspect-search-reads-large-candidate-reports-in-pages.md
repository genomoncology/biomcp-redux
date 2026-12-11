# 1479 — FAERS suspect search reads large candidate reports in pages

Status: OPEN.

## Outcome

A FAERS suspect-role search for a drug whose reports list very many co-drugs (adalimumab is the known case) completes: BioMCP reads the candidate reports in pages small enough to stay under its reply size limit, runs the suspect check, and returns reports or a working date-window advice, instead of failing as too large.

## Why

1475 found that adalimumab's 100 newest candidate reports come to 27 MB in one openFDA reply, over BioMCP's 8 MiB limit (one report alone lists 233 drugs, 3.2 MB). 1475 made the failure name its cause and offer `--drug-role any`, but the suspect-role search itself still cannot run for such drugs, and adalimumab is one of FAERS's most reported drugs.

## Starts from

The FAERS suspect-role candidate fetch in the adverse-event adapter (1472 and 1475 touched it). Fetch candidates in smaller pages (measure the page size against the largest live reports), keep the 100-candidate cap and 1472's window advice, and keep a single report over the limit as a named, explained failure for that report only.

## Keeps

The 8 MiB limit and every other check stay as they are. The request count grows only for searches that need it; measure and state the extra requests.

## Proof

The live adalimumab suspect-role search completes on the branch and fails as too large on main, recorded as a case if its replies fit the saved-reply rules, otherwise checked live in a job, with the reason stated in the ticket.

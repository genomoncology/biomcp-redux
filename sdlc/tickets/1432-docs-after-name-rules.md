# 1432 — docs-after-name-rules

Status: OPEN. Release-blocking. Merges into ticket/0401-refresh-docs-site, not main.

Milestone: 10

## Outcome

The docs site on ticket/0401-refresh-docs-site, after merging origin/main, describes what 1.0 does after today's name and status work: one drug name resolver (1420, 1426, 1428, 1431), one gene name rule across every gene-taking command (1421, 1427), the factual FDA label rule (1422), statuses when part of a search was unavailable (1416), IDs and names in other forms including dbSNP and legacy variant names (1417), the GTR sync time (1429) and the same-question notices and country aliases (1430). Every page, help example and llms.txt entry matches the code; no page says a name is used "as typed" where it is now resolved; dbSNP appears wherever sources are listed. No draft or placeholder language remains anywhere on the site. Site examples are re-recorded on the merged head.

## Why

Ian, 2026-12-08: "We want the website to be fully done. Make sure we do a full review of the documentation: that it's ready to go and that it covers all the features." The 1425 developer listed the pages that 1420–1422 change.

## Proof

- Proof: `make site-build docs-check landing-gate` on the merged head; a grep for draft, TODO, placeholder, "coming soon" and "as typed" with each hit justified; a fresh docs-review pass (skills/docs-review) graded A or better with every feature in `sdlc/features.md` covered.

## Starts from

- Starts from: ticket/0401-refresh-docs-site at 8fc8c49c8, `sdlc/features.md`, the 1425 developer's page list in `sdlc/tickets/1425-docs-launch-fixes.md`, and each ticket above.

## Added 2026-12-09

- The BioData family pages from 1400 are titled "BioData: Drugs" and so on, so site search never shows two pages with the same title (sdlc/plan.md line 16).

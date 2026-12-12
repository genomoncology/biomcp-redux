# 1502 — Reply schemas carry no definition their fields don't reach

Status: OPEN.

## Outcome

No published reply schema carries a definition that no field in it reaches. The reference pages' Shared types list holds only types that really appear in more than one reply, as the page says.

## Why

Flattening BioData records leaves their unused nested definitions in the reply schema's definitions: `TrialContact`, `TrialContactRole`, `TrialCoordinates`, `TrialSiteStatus` and `FiniteNumber` in the trial page since 1492, and `CitationContext` leftovers since 1468. Main already has nine such types. The Shared types page then lists types that appear in no reply field, which misleads a reader (1492 review).

## Starts from

Schema generation in core (`make schema-generate` and the code behind it); BioData's published-document comparison, which needs the same pruning; the site's schema reference generator and its Shared types rule. Runs after the closing tickets 1490 to 1493 land, since they regenerate the same schemas.

## Keeps

Every reachable definition and every reply. Schema IDs and majors change only where `make schema-release-check` requires it.

## Proof

A test that fails when a published schema has an unreachable definition; schemas and site pages regenerated; the docs check; `make site-build`; the fast check.

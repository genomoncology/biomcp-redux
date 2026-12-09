# 1439 — disease-search-possessives-and-unmatched-names

Status: OPEN.

## Outcome

`search disease` finds the disease a person names in ordinary spelling, and never answers with unrelated diseases when it has no match:

1. A possessive form finds the same top result as the plain form: `search disease "Alzheimer's disease"` ranks Alzheimer disease (MONDO:0004975) first, as `search disease "Alzheimer disease"` does, and `"Parkinson's disease"` ranks Parkinson disease (MONDO:0005180) first. The same holds for Huntington's, Crohn's and Hodgkin's, with straight and curly apostrophes.
2. A condition MONDO lacks is not answered with unrelated MONDO diseases. `search disease "mild cognitive impairment"` today returns X-linked intellectual disability, a congenital myopathy and a skeletal dysplasia; `search disease "limbic-predominant age-related TDP-43 encephalopathy"` returns zero rows. After this ticket each returns the matching concept from an ontology BioMCP's existing disease sources already serve, labelled with the ontology it came from, or, where no existing source has it, an honest empty result whose notice says no disease concept matched the name. Rows that match only scattered words of the query are not presented as matches.

## Why

Reported 2026-12-09 from a neurology investigation on the 1.0.0 release candidate, with the exact commands above. The possessive case hides the most common diseases behind rare familial subtypes; the second case is complete for the wrong thing, which is a proxy bug (Ian, 2026-12-08).

## Starts from

- Starts from: the disease search route and its ranking under `crates/biomcp-query/src/` (disease search and name matching), the OLS and Monarch adapters under `crates/biomcp-adapters/`, and the name rules of tickets 1421 and 1427 (gene names) and 1420 (drug names) for how a typed name is normalized once and reported in the reply. First reproduce each command on current main through a job and save the replies.

## Keeps

- Keeps: exact-name and ID searches that work today keep their first result; the reply says what was searched when a name was normalized, as the other name rules do; statuses stay honest (`absent` or an empty page is not `complete` with unrelated rows).

PM decision, 2026-12-09: no new data source is added in this ticket. If the fix for item 2 needs an ontology none of BioMCP's current disease sources serves (for example MeSH for the TDP-43 term), return the honest empty result and name the gap in the handoff; adding a source is a separate decision for Ian.

## Proof

- Proof: saved-reply cases for the commands above (both apostrophe forms; mild cognitive impairment; the TDP-43 term), each failing on main; a probe through a job of 20 eponymous diseases in plain and possessive form with equal first results, recorded in the ticket; the landing gate.

## Defers

- Defers: spelling variants of biomarker names in `search trial --criteria` ("p-tau217", "ptau217", "p-tau 217" return 13, 12 and 3 trials) are a separate idea for after 1.0: the registry's own text search decides those matches.

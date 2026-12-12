# 1501 — The article input's description says what a caller may write

Status: OPEN.

## Outcome

No published schema or error message describes a value as "A validated canonical ArticleInput string". The article input's schema description, which also appears in usage errors as the valid value, says in words what a person may write: for example a PMID, a PMCID, a DOI or a Europe PMC ID, as the article commands accept.

## Why

1496 replaced the same generic text for protein changes. It found the article input's version still in 15 published schemas. The text names an internal type and tells a caller nothing.

## Starts from

The description 1496 fixed for `ProteinQuery`; the article input type and the code that builds its description; the 15 schemas under `crates/biomcp-types/schemas`.

## Keeps

Every accepted and refused input exactly as today.

## Proof

`make schema-generate` with the schemas regenerated; a usage-error case showing the new text; the docs check; the fast check.

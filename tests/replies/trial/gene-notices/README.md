# Gene-word context

The two `.body` files retain the complete ClinicalTrials.gov search responses for `--condition "pancreatic cancer" --gene KRAS --phase 3 --status RECRUITING`, captured on 2026-11-05. Both return 11 total studies and the first ten in the same order. The case replays a reply recorded on 2026-12-30, after BioMCP began to leave out trials that match a gene only by a site's place (1715): 12 total studies, without the neuroendocrine trial NCT06943755, which names no KRAS and has a site in Graz.

- Original header projection: `search-current-main.body`, SHA256 `9e112923a35b97f31953f05a0ae476d06ef6033678e092c22656089d03b83f08`, 7,380 bytes.
- Additional eligibility, description and keyword projection: `search-gene-context.body`, SHA256 `81f264cbdaec1333fbcdc0548c3df86f23a41b7940d51b50a4aa0612810dcf71`, 47,813 bytes.

The cited trial's actual title says “Without KRAS Mutations,” and its inclusion text says “KRAS wild type.” The cases do not relabel this as an exclusion-heading-only mention or infer eligibility. In the older replies the neuroendocrine trial has no exact KRAS mention in the returned protocol fields.

The seven BRAF protocol rows, cursor and count are synthetic. They distinguish inclusion, exclusion-only and mixed wording, whole-word boundaries, unrelated “with or without” wording, negative context, pagination and count-only requests. The HGNC fixture is an explicitly synthetic two-row subset of an existing captured registry input. The version response reuses an older capture; it establishes no new source processing date.

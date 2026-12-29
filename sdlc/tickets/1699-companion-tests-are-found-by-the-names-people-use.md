# 1699 — Companion tests are found by the names people use

Status: COMPLETE.
Landed: 7ba966955192c05c3d955d0fc01a2fffac257135

Milestone: 1.0.4

## Outcome

FDA's companion test list is found by the names people use, for drugs and for markers.

## Why

With 1.0.3, at `--source fda-cdx`:

- Drugs without FDA's four-letter ending give 0: `trastuzumab deruxtecan` (Enhertu has 9), `amivantamab` (3), `cemiplimab` (2), `mirvetuximab soravtansine` (1).
- Markers: `MSI-H` gives 0 and `MSI-High` 6; `BRCA` gives 0 while 14 rows name BRCA1 or BRCA2; `CLDN18.2` gives 0 while FDA writes "Claudin 18 (CLDN18)".

## Cause

Whole-word matching in crates/biomcp-adapters/src/fda_cdx/biomarker.rs, where a hyphen is part of a word. Help comes only for names that HGNC knows (crates/biomcp-query/src/diagnostic/companion.rs, near line 200).

## Change

- A drug name matches with or without its ending, by the same function that 1694 uses. One function, not a second one.
- Only three marker shorthands expand on a literal miss. MSI-H means MSI-High, CLDN18.2 searches CLDN18, and BRCA searches BRCA1 and BRCA2 together. The reply says which words were searched.

## Proof

- Every drug of the list, asked without its ending: found.
- The seven names above as cases, red before.
- `BRCA1` alone doesn't gain BRCA2.

## Where this stands

Ready for another review. Companion searches recognize plain drug names. A source notice gives the row index, the FDA spelling and the proper name when a spelling correction found the row. The source cells and reply schema are unchanged.

The initial run included a temporary check that extracted 94 distinct generic spellings from the two FDA tables, removed their endings and checked the recorded row positions through the CLI. The seven searches now return 9, 3, 2, 1, 6, 14 and 1 rows in the order above. MSI-H keeps both negations. BRCA1 stays literal and returns the same 14 rows. All 14 name both genes, so this snapshot cannot demonstrate exclusion of a BRCA2-only row. Both correct forms of dostarlimab find rows 171, 210 and 213. Both forms of the misprint find only 171 and 213, with FDA wording intact.

The unchanged CLI at 6c0bbc0795 returned zero for all seven searches in separate replays of the 244-row capture. BRCA1 passed with 14. The whole-name boundary in fda_cdx/biomarker.rs:7 treats a hyphen as part of a name. Both row.rs:33 and search.rs:250 use that rule without checking other names in the drug or marker column. Earlier cases checked literal names and HGNC suggestions only.

`--name` uses `biomcp_types::biologic_suffix_base` on generic names in the drug column of both FDA tables. It also recognizes the full conjugate without `fam-` and the last ingredient after “and”. The diagnostic column keeps the existing whole-name rule. The separate `--regimen-partner` filter has no suffixed partner in this capture and is unchanged.

The three shorthands use a closed list in fda_cdx/biomarker.rs. A literal match anywhere in the individual table takes priority. Expansion happens before other filters and paging. Each physical row appears once, and the same terms determine negation. Other marker searches retain literal matching and HGNC guidance.

### Drug spelling check

Compared the 2026-11-13 `diagnostic/cdx-group-join` capture with the November 2026 Purple Book in `crates/biomcp-adapters/src/purple_book/seed.csv`. The 98 cells naming a BLA contain 103 mentions of 27 application numbers. The Purple Book has 25 of those numbers. Two spellings differ beyond spacing or an omitted suffix. Rybrevant (761210) prints `amivantamb` twice for `amivantamab-vmjw`. Jemperli (761174) prints `dostarlimag-gxly` twice for `dostarlimab-gxly`. No third misspelling appeared among the matched applications.

One Enhertu row (761139) separates nxki with a space. Beqvez (125786), Alhemo (761315) and Vyloy (761365) omit dzkt, mtci and clzb respectively. Each alternate spelling requires the brand and application in the same cell. The Purple Book snapshot lacks 761223 and 761428, so neither number supplies a correction. The Jemperli row for 761223 already prints `dostarlimab-gxly`. The Alhemo row also names 761315.

### Review follow-up

The four CLI calls failed against 705d7d5046. Anti-A and CLDN18.3 each found one unrelated row because biomarker.rs inferred a name from a prefix or a numeric ending. Both now return zero. Drug selection and name_match in row.rs used the same predicate. The amivantamab and dostarlimab calls each marked a misspelled cell as holding the requested words. Each now finds three rows, with name_match on the literal drug row and notices for the two corrected rows. Tests check the original FDA text, row numbers, spellings and notices.

The combined run passed 90 cases including the four regression calls in tests/cases/diagnostic/fda-cdx-names.yaml. The new diagnostic-cdx/literal-markers trial initially passed a line break from FDA to the CLI, and Clippy flagged JSON indexing in that trial. The corrected trial uses checked access and reads each printed line and each token from all 235 individual biomarker cells in the 244-row capture. It compares CLI totals and ordered row indices against literal matches, allowing only the three named expansions. The trial, workspace Clippy with all targets, and formatting all exited 0 on rerun. All 91 selected cases passed across the two runs.

The Opdivo Qvantig, Opdivo with MSI-H, and HER2-low searches are unchanged and tracked in 1709. Verification used recorded replies. No live read, full suite or landing gate ran.

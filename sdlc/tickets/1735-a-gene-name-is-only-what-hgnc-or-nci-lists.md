# 1735 — A gene name is only what HGNC or NCI lists

Status: OPEN.

Milestone: 1.1
Reader: yes, because a name could open the wrong gene.

## Outcome

A gene name opens a gene only when HGNC, or after it the NCI Thesaurus, lists that name.

## Problem

`respelled` in `biomcp-query/src/gene/name_rule.rs` drops a leading "c" from a name that HGNC doesn't list. No source states that rule. `COS` opens MID1 and says `complete`. `cTNT`, cardiac troponin T, offers TNNT1 and C16orf82; the right gene is TNNT2. Dropping hyphens and spaces has the same weakness: a name can land on another gene without a source for it.

## Change

- The rule for the leading "c" goes.
- A name is compared with HGNC's symbols, earlier symbols and aliases without regard to hyphens and spaces, and counts only when exactly one gene has it. HGNC lists `c-MYC` and `c-kit`, so `cMYC` and `cKIT` go on working.
- What HGNC doesn't list is looked up among the synonyms of gene entries in the NCI Thesaurus, which gives cTNT = TNNT2, c-Met and c-erbB-2, joined to HGNC by the gene's number or symbol in that entry, never by likeness.
- `cFos` and `cABL` are listed by neither. They are not found, and the reply offers the search that finds them.
- The decision page `does-biomcp-guess-meaning-from-text.md` loses the row on unknown gene names.

## Proof

- COS, cTNT, cMYC, c-MYC, cKIT, cMET, cFos, cABL, MST-1, CT-BP, recorded, red where they change.
- The names of the gene cases: none that a source lists is lost. Each that changes is named here with old and new answer.

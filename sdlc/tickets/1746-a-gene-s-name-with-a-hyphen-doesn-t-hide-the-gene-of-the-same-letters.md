# 1746 — A gene's name with a hyphen doesn't hide the gene of the same letters

Status: OPEN.

Milestone: 1.0.5
Reader: yes, because a gene's name could open another gene, and a known variant could read as absent.

Worth: S, a wrong answer in the released version that a doctor could act on.
Files: `crates/biomcp-query/src/gene/{resolve,name_rule,get}.rs`, the variant and trial searches that ask them, cases. After 1735 on main, then on the 1.0 line.

## Outcome

A gene's name written with a hyphen never hides the gene whose symbol has the same letters. `TSC-1 R692*` finds the variant of TSC1.

## Problem

Read on December 31, 2026, in 1.0.4 and on biomcp.org:

| Asked | Answers | Right |
|---|---|---|
| `get variant "TSC-1 R692*" clinvar` | `absent`, looked in CCL26 | TSC1 R692*, pathogenic, ClinVar 48885 |
| `get variant "BAP-1 R60*" clinvar` | `absent`, looked in RNF2 | BAP1 R60*, ClinVar 580226 |
| `search trial --gene COX-2`, `PARP-1` | 0, `complete`, looked for PTGER2, TIPARP | PTGS2, PARP1 |
| `get gene COX-2`, `PARP-1` | PTGER2, TIPARP, no word about it | PTGS2, PARP1, by UniProt's names |

HGNC lists these spellings as other names of those genes. Over HGNC's whole list, 110 spellings are another name of one gene while the same letters, without hyphens and points, are the approved symbol of another. Some rightly mean the first: P-gp is ABCB1, TTF-1 is NKX2-1, SF-1 is NR5A1. No rule of spelling can decide.

## Change

- Where the letters of a typed name are also another gene's approved symbol, or UniProt gives exactly this spelling to one other gene, the name has two candidates.
- UniProt's reviewed human record decides when it gives this exact spelling to one gene alone and that gene is a candidate. Otherwise HGNC's gene stays, as today.
- The reply always names the other candidate and offers the call for it.
- With a variant, the variant decides: when the first gene doesn't have it and the other one does, the answer is the other one's, and says so. When neither has it, both were looked at, and the reply says so.
- A search that finds nothing for the first candidate is `partial`, not `complete`, and offers the other.
- No list of names is kept.

## Proof

- A whole source: all of HGNC's names with a hyphen, a point or a slash, before and after; every change looked at. The 110 are in the ticket's evidence, the counts in the handover.
- The rows above and P-gp, TTF-1, SF-1, PD-1, CA-125, HER-2, IL-8, recorded: the first four red before the change.
- UniProt switched off or failing: as today, and the reply names both.

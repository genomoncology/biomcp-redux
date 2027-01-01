# 1746 — A gene's name with a hyphen doesn't hide the gene of the same letters

Status: COMPLETE.
Landed: 3dc8c65ae35a649beba42f805ede5a799ad64bd5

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

Counted over all 110 in the files of December 31, 2026:

| UniProt and NCI say | Spellings | Such as |
|---|---|---|
| HGNC's gene | 38 | P-gp, MIB-1, TSC-1 |
| the gene of the same letters | 19 | PARP-1, BAP-1, FGF-13 |
| different genes, or both | 17 | SF-1, TTF-1, TCF-4, TRAP-1 |
| nothing | 36 | HK-1, LAT-2, CR-2, RBP-1 |

`TSC-1` by itself so stays CCL26, by both sources, and the reply names TSC1. With `R692*` it is TSC1.

## Change

- HGNC's own file shows which names are in doubt: the name has a mark, HGNC gives it to one gene as an alias or earlier symbol, and the same letters are another gene's symbol, alias or earlier symbol. No other name is asked about: PD-L1, IL-6 and CTLA-4 stay `complete` with UniProt and NCI off.
- For a name in doubt, two sources are asked, UniProt's reviewed human record and NCI's thesaurus, for what each says of exactly this spelling.
- The letters are another gene's approved symbol: when all that the two say points to one of the two genes, that gene is opened. When they disagree, neither knows the spelling, or one of them can't be asked, every candidate is offered.
- The letters are only another gene's alias: HGNC's gene stays, unless both sources name one and the same other gene. NCI may list the name for HGNC's gene as well, as its record of PTGER2 does for COX-2; UniProt may not. Where a source names another gene, the reply names it and offers the call for it. Where none does, nothing is said. With one source missing, HGNC's gene stays and the reply is `partial`.
- With a variant, the variant decides: when the first gene doesn't have it and one other gene does, the answer is that one's, and says so. A gene has it only when a record states exactly that change. Every gene with the same letters is looked at, also one that no source gives the name. When none has it, all were looked at, and the reply says so.
- The note about another gene and the call for it always come together.
- A search that finds nothing for the first candidate is `partial`, not `complete`, and offers the other.
- No list of names is kept.

## Proof

- A whole source: all of HGNC's names with a hyphen, a point or a slash, before and after; every change looked at. The 110 are in the ticket's evidence, the counts in the handover.
- `B-RAF-V600E` in a trial search finds what `BRAF-V600E` finds (on December 31, 2026: 25 against 511).
- The rows above and P-gp, TTF-1, SF-1, PD-1, CA-125, HER-2, IL-8, recorded: the first four red before the change.
- UniProt or NCI switched off or failing: a symbol's letters leave every candidate on offer, an alias's leave HGNC's gene, and the reply says who is missing and is `partial`.
- PD-L1, IL-6, CTLA-4, HER-2, TNF-alpha and PD-L2 with both switched off: `complete`, and neither is asked.

## Where this stands

Built on January 1, 2027. The rule stands in `crates/biomcp-query/src/gene/spelling.rs`; what a change decides is in `crates/biomcp-query/src/variant/other_genes.rs`.

- **What changes:** UniProt and NCI are asked about a name only where HGNC's file shows another gene with the same letters. The search for a change in trials knows its gene however the gene's hyphens stand.
- **One place for the note and the call:** `NamedGene::settle` in `gene/name_rule.rs` needs the offer before it puts the note on a reply. A reply that still holds another gene without its call stops a debug build, and so every test, in `status::settle_get`.
- **What is deleted:** nothing.
- **What proves it:** `tests/cases/same-question/gene-hyphen.yaml`, recorded, and the program's answer for each of the 555 names in doubt.

Counts over HGNC's 11,899 names with a mark that belong to one gene and are no symbol themselves:

| The letters are | Names | Answer |
|---|---|---|
| another gene's symbol | 110 | 55 HGNC's gene, 17 the gene of the letters, 38 offered |
| another gene's alias | 445 | 437 HGNC's gene, 29 of them naming another; 8 the other gene |

The 8 are COX-2, ERG-1, IFI-4, IL-1RA, LUCA-1, MKP-X, RDC-1 and TR-AP. For COX-2, IFI-4 and TR-AP, NCI lists the name for HGNC's gene too.

Where the program differs from the table of votes: that table joined NCI's names by letters, this rule by the gene numbers in NCI's records. NCI gives BAP-1 to RNF2 and MAGI1, and UniProt gives it to MAGI1; so BAP-1 alone is offered, and `R60*` finds BAP1. SF-1 opens NR5A1. SLIT-1 and SLIT-3 stay with no other gene named.

Names with a mark in both genes, such as CT1.11 and CT11.1, are not compared: the letters are looked up among HGNC's names without hyphens and spaces. That leaves out 16 names, none of them one that the sources would move.

A record states a change when its title, its other names or its protein changes are exactly that change. ClinVar's name index counts only for a complete coding change: it finds c.17T>C for c.17, and reads the `*` of a stop as any ending. Asked for 20 genes of the 110, a change of ClinVar's own was found in the right gene each time. V600E was `absent` for 19 of them, and the 20th, NCAPG, has it.

Every command that takes a gene, asked with TSC-1 and PARP-1, gives the note and the call together, and 0 is `partial`. `get study --gene` stays `failed` where cBioPortal doesn't know HGNC's gene, as it is for that gene's symbol. `search gene` searches words and reads no name.

Not changed here: `BAP1 V600E`, without a hyphen, still offers two ClinVar records whose text only mentions V600E, and says that ClinVar files it under them.

`search diagnostic --source fda-cdx` is unchanged: none of FDA's 246 companion rows holds a name in doubt.

The 1.0 line already reads a gene in front of a change in trials, and finds cell lines by gene number. This rule also needs there: the reader of NCI's gene names (`ncit/gene.rs` and `ncit/keyed.rs`), HGNC's lookup without hyphens and spaces, and then the whole of this change. That line has no NCI drug search, so that part is left out.

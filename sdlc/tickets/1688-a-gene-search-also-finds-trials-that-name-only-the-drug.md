# 1688 — A gene's trials lead to those that name only a drug against it

Status: COMPLETE.
Landed: 2dfe8708bb59c916046640d6fc6b1fefc546a549

Milestone: 1.1, after 1706

## Outcome

A reader who searches trials by gene is led in two calls to the trials that name only a drug against it.

## Why

NCT07900789 is a Phase 3 trial of HRS-4642, a drug against KRAS G12D. Its record doesn't say KRAS, so a search for the gene misses it. A report made on December 28, 2026, found such trials only by searching about 190 drug names one at a time. `search trial --drug-stages HRS-4642` finds it since 1706, but no reply shows the way there.

## Change

Two `next` steps. Neither makes a request that wasn't made before, and nothing else in these replies changes.

- The first page of `search trial --gene G` at ClinicalTrials.gov, as a plain list of trials, offers `search drug --target G` and says in one sentence why. There is no step when the name is no gene, or when the source `ncit` is disabled.
- Each page of `search drug --target G` that has drugs offers `search trial --drug-stages` with its first 20, by the names that NCI gives them, and says so. When the page has more, it says that `--limit 20` gives each page its own call. A drug that NCI only describes is left out. The page stays within 18,000 characters.

## Proof

- KRAS's trials offer the target's list, and that list the stages of its first 20 drugs. Both steps, sent as they stand, answer, on the command line and as a tool call.
- Live, both steps from the gene for KRAS, KIT and EGFR, and for KRAS until NCT07900789 stands in a reply.

## Where this stands

Built: two `next` steps, each with one sentence. Neither makes a request of its own.

- **From the gene's trials:** `trial/gene_notice.rs` adds the step after the reply's other steps. It holds for every plain first page with `--gene`, also beside a condition or a variant. A cytogenetic band never gets this far, since it names no gene. The step says `--source ncit`, as the list's own next page does.
- **From the target's drugs:** `drug/ncit.rs` takes the page's first 20 drugs that have a name of their own, by `usable` in `ncit/batch.rs`: the first of NCI's name and other names that a trial may use, so `KRAS G12D Inhibitor HRS-4642` goes as `HRS-4642`. A name of more than 12 words is left out too, since the registry refuses it.
- **Page size:** the step and its sentence count toward the 18,000 characters, so a long list is cut a little earlier: KRAS's first page has 82 drugs and had 87. The tokens of earlier pages still open. The longest page of KRAS, KIT, MET, EGFR, ERBB2, ALK and VEGFA has 17,257 characters.
- **Changed cases:** `gene-notices-context`, `gene-not-place`, `variant-codon` and `wider-zero` gain the sentence or the step, and the two cases of a target's list with `--limit` the step. The byte limit of `wider-zero` rises from 1,541 to 1,679 for them.

### Followed live on December 31, 2026

| Gene | Trials of the gene | Drugs in the list | What the third call shows |
|---|---|---|---|
| KRAS | 1,064 | 92 | 20 drugs, 15 with a tested phase, such as divarasib, Phase 3, NCT07541170 |
| KIT | 6,603 | 69 | 20 drugs, 19 with a tested phase, such as bezuclastinib, Phase 3, NCT05208047 |
| EGFR | 8,225 | 258 | 20 drugs, 17 with a tested phase, such as andamertinib, Phase 3, NCT06281964 |

For KRAS with `--limit 20`, NCT07900789 stands in the seventh call, as the Phase 3 trial of HRS-4642: the gene's trials, then three pages of drugs, each followed by its call for stages. The reader adds `--limit 20` to the first list call, as the sentence on the list says; every other call is a ready step. A reader who turns the pages first needs five calls.

### Open

- `usable` doesn't recognize every description: "Anti-K-RAS G12D mTCR-transduced Autologous Peripheral Blood Lymphocytes" is in KRAS's step and finds no trial.
- Salts take places of their own: abivertinib stands three times in EGFR's first 20, with the same trials.

### Measured on December 31, 2026, live, one request at a time

Drugs are the rows of `search drug --target` (debug build of main, `--fresh`). Names are NCI's preferred names, codes, brands and synonyms, without descriptions, as `ncit/batch.rs` picks them. Groups hold at most 60 names or 1,800 characters, as the stage search packs them.

| Gene | Drugs | Names | Groups | Trials of the gene | Trials naming a drug | Added | Of these, the drug is tested | Seconds: list, names, trials |
|---|---|---|---|---|---|---|---|---|
| KRAS | 92 | 316 | 6 | 1,064 | 380 | 102 | 86 | 6.7, 2.3, 1.4 |
| KIT | 69 | 263 | 5 | 6,603 | 4,440 | 4,143 | 3,127 | 8.8, 2.3, 6.8 |
| MET | 95 | 372 | 7 | 27,822 | 1,045 | 616 | 438 | 6.4, 1.7, 2.5 |
| EGFR | 258 | 984 | 17 | 8,225 | 5,254 | 2,830 | 2,152 | 9.1, 3.9, 9.0 |
| ERBB2 | 195 | 798 | 15 | 5,295 | 3,082 | 725 | 479 | 7.0, 2.0, 7.2 |

"The drug is tested" comes from a rough script (the drug is an intervention of an experimental arm and not of every arm, or all arms are experimental), not from `ctgov/stages/arms.rs`, so those numbers and the two tables below are approximate.

By the most specific drug that finds the trial. "This target only" means that NCI's target field names nothing else; "class only" means that NCI has the drug only in a class against the target.

| Gene | This target only | Several targets | Class only |
|---|---|---|---|
| KRAS | 77 | 1 | 8 |
| KIT | 23 | 2,685 | 419 |
| MET | 80 | 339 | 19 |
| EGFR | 1,565 | 549 | 38 |
| ERBB2 | 166 | 287 | 26 |

- KIT: rivoceranib, sorafenib, imatinib, sunitinib and dasatinib bring the most. Only 115 of the 3,127 name a gastrointestinal stromal tumor or a mast cell disease in their conditions or title. Others are, for example, NCT07907354 (rivoceranib in breast cancer) and NCT03347292 (regorafenib in liver cancer).
- MET: cabozantinib brings the most, mainly in kidney cancer.
- One request that holds the gene and all names works for KRAS (1,166 trials, which is 1,064 + 102) and KIT (10,746, which is 6,603 + 4,143). It gives an exact total that counts each trial once. For MET, EGFR and ERBB2 the registry refuses it as too long (414).
- The example stands: NCI lists HRS-4642 (C192673) under KRAS G12D, and NCT07900789 is among the added trials and not among the gene's.

The first plan, an option that adds these trials to the gene search, was dropped for these numbers: 4,143 more trials for KIT drown the gene, and a rule that keeps only one-target drugs loses imatinib for KIT and daraxonrasib for KRAS.

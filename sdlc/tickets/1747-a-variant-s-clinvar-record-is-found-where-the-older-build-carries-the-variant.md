# 1747 — A variant's ClinVar record is found where the older build carries the variant

Status: OPEN.

Milestone: 1.0.5
Reader: yes, because a variant's own ClinVar record is left out.

Worth: S, a wrong answer in the released version that a doctor could act on.
Files: how an rs number is compared with ClinVar's records (1698), cases. On main and on the 1.0 line.

## Outcome

`get variant RSID clinvar --build GRCh37` shows the variant's own ClinVar record, also where that build's reference base is the variant itself.

## Problem

Read on December 31, 2026, in 1.0.4 and on biomcp.org. On GRCh37 these places carry the rarer base as reference, so the change runs the other way round, and the record is taken for another change:

- `rs6025` (factor V Leiden): ClinVar 642 is missing, only 226007 is named. GRCh38 is right.
- `rs776746` (CYP3A5*3): 5066. `rs1801265` (DPYD): 435. `rs16947` (CYP2D6): 242771.
- `rs16947` on GRCh38 shows 598267, marked as unchecked, instead of 242771, which fits exactly.

## Change

- A record is compared by the alleles that ClinVar states for the asked build, both the reference and the changed base. A record of the same two bases at the same place is this variant's, whichever of them the build carries, and the reply says when the build's reference is the changed base.
- An exact match goes before one that couldn't be checked.

## Proof

- A whole source: every place where GRCh37 and GRCh38 carry different bases and ClinVar has a record with an rs number, taken from ClinVar's own file (`variant_summary.txt.gz`, both builds), before and after. Counts in the handover.
- The four above, recorded: red before the change. 1698's 134 rs numbers answer as before.

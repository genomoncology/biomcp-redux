# 1747 — A variant's ClinVar record is found where the older build carries the variant

Status: COMPLETE.
Landed: dca641513667d6217ad9f703df85f597b57ced8a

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

- Compare the location and both bases ClinVar states on the requested build. A record can describe a change on that build even when its canonical GRCh38 bases are identical.
- For an rs number, gene and protein change or transcript name, show the record and say when the build carries its base. For an explicit genomic substitution away from that base, explain the direction and offer the reference record separately. Attach only the record of the typed change.
- Prefer a confirmed match to an unchecked number.

## Proof

- A whole source: every place where GRCh37 and GRCh38 carry different bases and ClinVar has a record with an rs number, taken from ClinVar's own file (`variant_summary.txt.gz`, both builds), before and after. Counts in the handover.
- The four above, recorded: red before the change. 1698's 134 rs numbers answer as before.
- Check both directions of the two builds by rs number and genomic change. Record the GRCh37 LDLR and F5 substitutions.

## Where this stands

The summary filter in `clinvar/stated.rs` discarded GRCh38 reference records before comparing GRCh37. The archive comparison now uses the requested position and both VCF bases. In `variant/stated.rs` a typed change gets its own record and a separate call for the reference. The rs lookup keeps its record and names both when both exist.

Projected from ClinVar's table, 332 GRCh37 and 175 GRCh38 changes matched. The opposite directions offered 331 and 175 records separately. For rs4970850 ClinVar gives A>G and C/C, with no common base to justify the reverse. All 260 checks with both records at 65 sites passed. Live checks covered nine sites on both builds.

The earlier 141 comparisons held. The exact 134 inputs were unavailable. MyVariant placed three other records elsewhere on chromosome X.

The three wire and size tests now share the recorded 13961 allele. Their old classification-only reply triggered a second lookup. All eight live BRAF request counts matched 1.0.4.

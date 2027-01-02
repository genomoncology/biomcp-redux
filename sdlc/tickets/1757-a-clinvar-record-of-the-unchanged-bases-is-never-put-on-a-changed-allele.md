# 1757 — A ClinVar record of the unchanged bases is never put on a changed allele

Status: OPEN.

Milestone: 1.1
Reader: yes, because a benign "no change" record shown on a changed allele, or a pathogenic record on the wrong base, is a wrong clinical answer.

Worth: A, wrong on main since 1747 landed; right in 1.0.4. It blocks 1.0.5, which carries 1747.
Files: where a ClinVar record is joined to a candidate allele of an rs number (the change of 1747), cases

## Outcome

A ClinVar record is shown on a candidate allele only when the record describes that allele's own base change on the build asked. A record of the unchanged bases is named beside the candidates, as in 1.0.4, never inside one.

## Problem

Read on January 2, 2027 by a fresh reader and asked again by the project manager, main and the 1.0.5 branch alike:

- `get variant rs10774054 clinvar`: the candidate `chr12:g.2682039G>A` carries `clinvar:136640`, "NM_000719.7(CACNA1C):c.5445-511=", with its assertions, the first "Benign". ClinVar files 136640 as G to G on GRCh38 and holds no record for G>A. 1.0.4 said the record is "not one of these alleles". The call the reply itself offers, `get variant chr12:g.2682039G>A --build GRCh38`, says the record describes the other base and attaches nothing: the program contradicts itself.
- `get variant rs2004640 clinvar` answers `complete`, resolved, for T>G with record 3396.
- 254 of ClinVar's 333 rs numbers with such a record are affected; none in 1.0.4.
- On GRCh37, `get variant rs6025 clinvar --build GRCh37` puts record 642 (factor V Leiden) on `chr1:g.169519049T>C`, which ClinVar files as record 226007.

A note in each reply names the base the record describes, but the record sits inside the wrong allele.

## Change

- The join of a ClinVar record to a candidate is by the record's own reference and alternate base at its position on the asked build, as ClinVar states them; a record whose two bases are equal on that build belongs to no changed candidate.
- What 1747 mended stays: on GRCh37, a variant for which that build itself carries the changed base gets its own record, on the allele that ClinVar files it under.
- The reply and the call it offers agree.

## Proof

- Red first: the three calls above.
- The whole source: every rs number for which ClinVar's table has a record with equal bases on either build (333 on GRCh38 on January 2, 2027), on both builds: no such record inside a changed candidate; each named beside them. Every rs number of 1747's whole-source run still gets its record, on the allele ClinVar files it under; counts before and after and each that differs.
- For every candidate that carries a record, following the offered call gives the same record.
- No reply loses a field; `make compatibility-check` passes.

# 1757 — A ClinVar record of the unchanged bases is never put on a changed allele

Status: COMPLETE.
Landed: b4ae2a1b67776404e9d3fedd42a17ee9329d0546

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

## Where this stands

Said back before the code (builder, January 2, 2027):

- What changes: a ClinVar record is joined to a candidate by the two bases ClinVar's archive states at the candidate's position on the asked build (`positionVCF`, `referenceAlleleVCF`, `alternateAlleleVCF`, the same fields as the table `variant_summary`). Equal bases mean the record describes the unchanged base: it is attached to no candidate, named once in a note and offered as a call of its own.
- What gets deleted: the rule of 1747 that read the other build's bases to attach such a record to "the other base" of an rs number, and the note that named the candidate it sat in.
- What will prove it: the three calls fail on main and pass here; every rs number for which ClinVar's table has a record with equal bases on either build, asked on both builds, before and after, judged by the table.

Done on main's line (January 2, 2027):

- The archive's own two bases on the asked build decide. Equal bases: the record is attached to nothing, named once and offered as a call. This also holds where the only candidate is a duplication (rs5819844, rs11342077) and where ClinVar's records are themselves the candidates (rs2001030); 1747 had dropped or misplaced those names, which 1.0.4 gave.
- The whole source: 719 rs numbers for which ClinVar's table has a record with equal bases on either build, each asked on both builds. Equal-base records inside a changed candidate: GRCh38 259 before, 0 now; GRCh37 167 before, 0 now. Records on the allele the table files them under: GRCh38 449 before, 454 now; GRCh37 539 before, 609 now. None lost; nothing that 1.0.4 named is missing.
- Not named, as in 1.0.4: an equal-base record of an rs number whose candidates all have their own record (77 on GRCh38, 57 on GRCh37). No search is made then; naming them would cost every such lookup more requests. Example: rs6280, record 515934.
- On GRCh37, six rs numbers that MyVariant does not list there still answer with ClinVar's record itself, under its own number and on no allele, as in 1.0.4 (rs1179127435, record 731289).
- Unchanged and not part of this: `get variant rs2001030` without a section fails in 1.0.4 too, because MyVariant's row A>A can't be read.

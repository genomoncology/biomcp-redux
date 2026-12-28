# 1698 — An insertion or deletion asked by rs number gets its ClinVar answer

Status: OPEN.

Milestone: 1.0.4

## Outcome

A known insertion or deletion asked by its rs number gets its ClinVar answer.

## Why

With 1.0.3, `get variant rs113993960 clinvar` (CFTR F508del) and `rs80357906` (BRCA1) come back `partial` without a ClinVar record. So do BRCA1 rs80357914, GJB2 rs80338939, HEXA rs387906309 and NOD2 rs2066847. ClinVar's own search finds each of them. `get variant "CFTR F508del" clinvar` finds its 134 records. Six single-letter changes all worked.

## Cause

MyVariant keeps the ClinVar number on a record that is written differently, and we join only on that number (crates/biomcp-query/src/variant/assertions.rs, near line 157). The Allele Registry is asked only for population data and with at most one row (population_identity.rs, near line 40). With two candidates, population, CIViC, predictions and COSMIC are lost too.

## Change

- When an rs number leads to no ClinVar number, ask ClinVar itself for the rs number, and take a record only if it states that rs number.
- Two alleles at one place stay two: the reply shows each with its own records and never picks one by itself. That matters more than finding something.
- The other sections lost to the same cause follow if the same join cures them; if not, the ticket says which remain.

## Proof

- The six above, red before: the ClinVar number equals the one that ClinVar's own search gives.
- An rs number with several alleles, rs334 among them: each allele keeps its own classification.
- Six single-letter changes answer as before.

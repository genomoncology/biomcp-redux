# 1476 — Short drug names are judged per source, so formulas reach openFDA

Status: OPEN.

## Outcome

A short drug name (two to four letters) is judged for the source it is sent to, not by PubMed alone. Chemical formulas such as KCl and NaCl, which name the salt in nearly every openFDA recall and label, are searched in openFDA, while PubMed still leaves out short names that mostly mean something else there (KCl is King's College London in 44% of its PubMed hits).

## Why

1473 (review accepted at e207bbfb6) made every short source name pass a PubMed "mostly names the drug" measurement before any source searches it. The 1473 reviewer found the measurement misjudges formulas, because authors write the formula without spelling out the name: in openFDA recalls, 14 of 16 KCl recalls and 81 of 85 NaCl recalls never spell out the name. Leaving KCl out cut the potassium chloride recall search from 70 to 56 recalls, a loss against main.

## Starts from

`crates/biomcp-query/src/drug/abbreviations.rs` and its caller `crates/biomcp-query/src/drug/name_fit.rs` (whose comment still says "abbreviation" and names 1465: update it). Options the reviewer named: measure short names per source (PubMed and openFDA separately), or send short names to PubMed only as title and abstract terms. Pick the simpler one that restores the openFDA recalls without reopening the 1465 article-search bug.

## Keeps

Every inclusion is measured; no unmeasured exception list. The PubMed article behaviour 1465 and 1473 fixed stays fixed. The honest reason wording from 1473 stays.

## Proof

A potassium chloride recall case that returns the 70 recalls main returns (fails on 1473's rule, passes on the branch), and the 1465 and 1473 article cases still pass.

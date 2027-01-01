# 1743 — A new drug counts whichever of its first approvals says so

Status: OPEN.

Milestone: 1.1
Reader: yes, because a new drug left out of a year reads as one that FDA didn't approve as new.

Worth: A, a wrong "none" on main since 1711; in no release.
Files: `crates/biomcp-adapters/src/drugsfda/map.rs`, the caution of `--novel-drugs`, cases

## Outcome

`--novel-drugs` holds every drug that Drugs@FDA files as a new one, and says which drugs FDA's file doesn't hold.

## Problem

Read on December 31, 2026, against FDA's own list of novel drugs, 1985 to 2025:

- Rydapt (midostaurin) is missing, by name and in 2017. FDA approved two original submissions on April 28, 2017: ORIG-1 "Efficacy" and ORIG-2 "Type 1 - New Molecular Entity". The program reads the lower number. Of the 1,788 applications with a Type 1 submission it is the only one of this kind; Zurzuvae and Awiqli have ORIG-2 alone and are right.
- Drugs taken off the market are missing without a word: NeutroSpec (2004), Erwinaze (2011), Belviq (2012), Blenrep (2020), Pepaxto (2021). 2021 gives 49, and FDA lists 50. openFDA's file doesn't hold them. The caution speaks only of years before 2004.

## Change

- Of the original submissions approved on the first day, one with Type 1 makes the drug a new one, whatever its number.
- The caution says for every year that FDA's file leaves out some drugs that were withdrawn, and an empty answer carries it too. No list of such drugs is kept.

## Proof

- Rydapt by name, by midostaurin and in 2017, recorded: red before. Belviq's empty answer carries the caution.
- Every year from 1985 to 2026 before and after: only 2017 changes, by one.

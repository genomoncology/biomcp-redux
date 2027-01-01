# 1743 — A new drug counts whichever of its first approvals says so

Status: COMPLETE.
Landed: 45bc6e3396069b09aa837a90c82bc05cad875565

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

## Where this stands

Built; a fresh reader comes next.

- **Changes:** of the original submissions approved on the first day, the program reads one with Type 1, and then the lowest number. Every `--novel-drugs` answer, an empty one too, says that Drugs@FDA leaves out some drugs that FDA approved as novel, or doesn't mark them so. That holds for all 44 below. Rydapt's `original_approval` therefore names submission 2 wherever a search shows it; the date stays.
- **Whole file:** of openFDA's 29,551 applications one changes, NDA207997 Rydapt. Through the program, every year from 1985 to 2026 stays the same but 2017, which goes from 46 to 47.
- **Against FDA's compilation, 1985 to 2025:** FDA lists 1,387 drugs and the program 1,358 applications. 44 of FDA's drugs aren't counted here:
  - 36 have no application in the file: Suprol, Seldane, Protropin (1985); Enkaid, Orthoclone OKT3, Roferon-A (1986); Hismanal, Photoplex (1988); Eminase (1989); Actimmune (1990, under its first number); Ceredase (1991); Manoplax, Omniflox, OncoScint (1992); Eprex (1995); CEA-Scan, Verluma, Retavase (1996, under its first number); Duract, Posicor, Infergen, Neumega, Zenapax (1997); Refludan (1998); Tequin, Wellferon (1999); Mylotarg (2000); Xigris (2001); Bexxar, Amevive, Raptiva (2003); NeutroSpec (2004); Erwinaze (2011); Belviq (2012); Blenrep (2020); Pepaxto (2021).
  - 6 are in the file without an original submission: Femstat (1985), Parathar (1987), Osmovist, Dalgan (1989), Renormax (1994), Normiflo (1997).
  - 2 have another class or none there: Oncaspar (1994, Type 3) and Myoscint (1996).
- **The other way:** 10 applications are Type 1 in the file but not in FDA's compilation under that number: indium In-111 chloride (1994), Estrovis (1996), Butazolidin (1997), Retavase (1998), Actimmune (1999), Nexlizet and a second gallium Ga-68 gozetotide (2020), Sunlenca's second number (2022), Nemluvio's second (2024), Datroway's second (2025). Five drugs count twice because both their numbers are Type 1: Lotemax with Alrex, Emflaza, Nuzyra, Xenleta, Iomervu. Ifex stands a year earlier in the file (1987) and Oculinum two years later (1991).
- **Not done:** the caution doesn't say which drugs are missing, nor for which of the three reasons; the file can't tell.

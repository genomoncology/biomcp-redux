# 1739 — One table decides which drug a name means

Status: WITHDRAWN.

Reason: Ian stopped the drug name table for good on January 2, 2027: no table of our own that merges sources. Three readers had found wrong drugs in it. The branch (3076b9b8135e), the evidence and the names stay as test cases.
Reader: yes, because a name could open the wrong drug; the reader draws names of their own from every class of medicine.

Worth: A, because the milestone needs it: one owner for drug names is part of 1.1.
Files: a new script and table, one new module that asks it, its tests, the release check, AGENTS.md
Initiative: [one answer to which drug a typed name means](../initiatives/drug-names.md)

## Outcome

Step 1 of the design. The program holds one table of drug names and one function that asks it. The next tickets move the commands onto it, one at a time.

## What to build

1. A script that builds the table from the five sources in the design, by the publishers' numbers alone. The same files give the same table, byte for byte. It writes each source's date into the table and prints what changed since the last one: drugs, names and joins added and gone.
2. The joins, with their refusals, exactly as the design states them. For each join and each refusal the table can say which source decided.
3. One function: name in; the drugs, the form that was asked for, and the source behind each reading out. It says "group" for a group and "protein" for a target that isn't a drug.
4. A check that a release runs: it stops when a source is older than two months, when a UniProt number doesn't fit its target's name, or when one of the names below changes its answer.

Targets go into the table as the design says; no command shows them yet.

5. The credits for EMA and NCI, with the file's date, in the table and in the notices shipped with the program.

A brand whose contents a source gives only in part is marked so (HyQvia). Where the sources don't settle whether two substances are one drug, they are two.

## Which source states this?

Every reading carries its source. No list of words is kept: not of salts, elements, codes or short names. A case that no source settles stays open and is named in the handover.

## Done when

These names give these answers, from the table alone:

- isosorbide mononitrate, sodium iodide I-131, strontium-89 chloride, heroin, tegafur, parecoxib, iproplatin: each its own drug.
- perindopril erbumine, clobetasol propionate, haloperidol decanoate, pantoprazole sodium, topotecan hydrochloride: the drug, with the form named.
- Copalia HCT, Fosavance, Mysimba, Qsiva, Trikafta, Cabenuva, Suprep: all their ingredients.
- MMF, CM-101, Colace: every reading, each with its source.
- KRAS, MET, RET, choice, K+ 45: no drug; KRAS is called a protein. insulin: a group.
- The recorded names in `crates/biomcp/tests/runner/drug_names.jsonl` give the drug of the recorded answer; the ones that don't are listed with the reason.

The table adds at most 3 MB to the program, and a lookup makes no request and takes less than a millisecond after the first. `AGENTS.md` says in two lines where a drug name is decided and how the table is refreshed.

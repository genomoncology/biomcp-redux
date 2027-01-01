# 1739 — One table decides which drug a name means

Status: OPEN.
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

## Where this stands

Built. `scripts/drug_table.py` decides what a name means, `scripts/drug_table_joins.py` which substances are one drug, `scripts/drug_structures.py` compares FDA's structures and `scripts/drug_table_sources.py` reads the files. `crates/biomcp-adapters/src/drug_table/` ships the table (2.7 MB) and looks names up. Nothing is deleted and no command changed. In an unoptimised build the first name takes under half a second and each later one about 0.01 ms. The names above, both readers' wrong answers and the recorded names are one test of the shipped table; the joins and refusals have a test on records cut from the publishers' files.

Every join is checked against FDA's published structure. Over the whole of FDA's file 9,148 joins stand, where the table before this check had 9,745: 598 were refused, 34 lead to another parent and 1 is new. The build writes the ground of every join, and of every refusal, to `FOLDER/drug-joins.tsv`, with FDA's number, and marks FDA's entries that contradict themselves, such as piritramide ditartrate, whose active part is given as pholcodine. Of the 598:

| Why the join was refused | Joins | On sale |
| --- | --- | --- |
| No structure, and one publisher alone | 339 | 5 |
| The parent is the small partner of a bigger part | 102 | 0 |
| The parent isn't a part of the structure | 62 | 2 |
| FDA's active part is another one | 25 | 1 |
| Another mirror form | 19 | 0 |
| Another salt | 13 | 0 |
| An INN of its own | 12 | 9 |
| FDA's name of the form opens with another drug's | 11 | 0 |
| RxNorm gives another parent | 7 | 6 |
| A part without a number, or a single element | 8 | 1 |

How the rules are read where the data left room:

- An ester holds its drug when water frees it: haloperidol decanoate, clobetasol propionate.
- FDA's active part refuses a parent without one of its own, unless the structure shows that part inside the parent (perindoprilat in perindopril). After that refusal only a separate part of FDA's own structure may follow. So fospropofol disodium stands alone, linked to fospropofol.
- A small partner or another mirror form is joined only when FDA and RxNorm both join it, and a small partner also when FDA's active part names it and the bigger part is no drug.
- The INN rule has no exception. Phenobarbital sodium, colistimethate sodium and penicillin G benzathine have an INN, so they stand apart from phenobarbital, colistimethate and penicillin G, each with its link. A salt or hydrate of such a form follows the form: azilsartan medoxomil potassium is azilsartan medoxomil.
- A refused join keeps its link, its source and the reason: `kept_apart` in the adapter. It never counts as the same drug.

What the data asked for beyond the design's words, each from a publisher's number or field:

- RxNorm files a conjugate as a form of its antibody, so Kadcyla and Enhertu also read as trastuzumab. A brand's contents now come from RxNorm's precise ingredient. A form without FDA's number takes the one on its products' labels, which RxNorm carries, if RxNorm ties that substance to the same ingredient; otherwise its ingredient's, unless another form of that ingredient is a drug of its own.
- Two substances join by number only. Matching them by name made phenylbutyrate the ester phenyl butyrate.
- "Hyphens and spaces don't count" also joins cyclosporine to cyclosporin E. FDA's official name, typed with its own spaces, decides.
- A brand's contents are in part when FDA's directory calls it a kit without contents and only EMA names any.
- NCI's retired entries are left out. An NCI combination is read as its ingredients when the table knows each one.
- A UniProt number fits when UniProt's name holds FDA's, or FDA's name holds the gene.

The release check covers the age of the sources. The UniProt numbers are checked while the table is built, and the names by the adapter tests, which a release runs too.

Of 475 recorded names with an answer, 411 give that drug and 40 record no comparable ID. The other 24:

- Same drug, another record of it: Lexapro, Akynzeo, insulin glargine, Lantus, semaglutide, Ozempic, Wegovy, enoxaparin, enoxaparin sodium, liraglutide, tirzepatide, troglitazone, zinc oxide, zinc sulfate, epoetin alfa (FDA's broader epoetin).
- Another answer: insulin is a group; divalproex sodium is a drug apart from valproic acid (WHO numbers them apart); glucose is apart from dextrose; sacubitril/valsartan is FDA's complex, where the record shows sacubitril alone; Prestalia holds perindopril arginine, which FDA calls an active part of its own, not perindopril.
- Not in the table: Robitussin (only longer brands, and neither RxNorm nor NCI lists the short one), sacubitril with valsartan, and two that aren't names (DPT0O3T46P, NDA 021588).

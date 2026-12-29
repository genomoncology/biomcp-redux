# 1684 — New drugs are found by every name in the NCI Thesaurus

Status: OPEN.

Milestone: 1.1

## Outcome

A person who asks about a new drug finds it by any of its names, code names included, and reads what it acts on, from the NCI Thesaurus. A trial search for that drug uses those names too.

## Why

New drugs are in the NCI Thesaurus before other sources have them. Zoldonrasib isn't in ChEMBL; the Thesaurus has it as C201828 with the names RMC-9805, RM-036 and others, and a definition: an "orally bioavailable covalent tri-complex inhibitor of the oncogenic KRAS substitution mutation G12D". Of eight new drugs tried on December 28, 2026, all eight were there, and three had a definition.

For the question "which drugs act on this target" it is also the missing source: in a measured run BioMCP named 96 of 108 KRAS drugs, but only 54 with a source that says so. Own scripts had 71. (Counted with the key corrected on December 28, 2026.)

Of the 54 it left without a source, NCI's target field names KRAS for 27. For most of the 54, no reply of that run held words that tie the drug to KRAS. So this ticket comes first in 1.1.

## The source

- `https://api-evsrest.nci.nih.gov/api/v1`, keyless. The search is `/concept/ncit/search?term=…&include=synonyms,definitions`.
- Terms: "The NCI Thesaurus™ is released under the Creative Commons Attribution 4.0 International license (CC BY 4.0)" (<https://evs.nci.nih.gov/ftp1/NCI_Thesaurus/ThesaurusTermsofUse.htm>). So it is an attribution source.
- The page doesn't speak of names and definitions that other contributors gave. Each carries its `source`: use NCI's own, and look at each other contributor before using theirs.
- No stated rate limit was found. Ask one at a time, and keep replies.
- The version is in the reply's metadata; 26.12b was the latest on December 28, 2026.

## Change

An outside reading of the first design, with NCI's files and interface, made it smaller (December 28, 2026).

- **From a target to its drugs:** `drug search` with `target: KRAS` answers, where it is refused today. One search with inverse associations gave the target links of KRAS (60 KB), one list request all 83 records with names, parents and targets (151 KB). Each drug comes with its names, its concept link, the version, and how it is tied to the target:
  - the target field (`Has_Target`), with the mutation if NCI names one,
  - the class, such as `KRAS G12D Inhibitor`, shown apart: BI 1701963 stands in the class Pan-KRAS and acts on SOS1.
  - A word in a definition is no evidence and isn't used: zotatifin's definition names KRAS, and it binds eIF4A.
- **Asked live, with a saved copy** by version, like other live sources. Packing it (46 MB zipped, 756 MB open) comes only if the live way proves too slow or too often down: on the same day five searches in a row answered 504. Measure over three days first.
- **Names for the trial search:** the lookup in `trial/drug_names.rs` returns at the first source that answers (`drug/search_names.rs`), so a name that only NCI has is lost if NCI is just added at the end. The names of NCI join those found before. NCI has the code name of four of five drugs below; for icotrokinra PubChem has all three.
- **Other names that trials state** are used only if a second source or a second trial says the same: NCT07492342 calls sintilimab another name of fulzerasib.
- **The list of a target's drugs is short enough to arrive whole:** at most 18,000 characters a page, for the reason in 1687.
- **When NCI doesn't answer,** the reply is `partial` and says so. Never a shorter list without a word.
- **What it can't do is said in the reply:** many drugs are known only from their trials. The next call is the trial search for the target.

## Not in this ticket

Diseases and biomarkers. The rest of the hierarchy. Definitions as cards. A general search of the Thesaurus. Joining this into every drug search.

## Proof

- Trials found by the name alone, today and after: icotrokinra 4 of 17 (JNJ-77242113, JNJ-2113, PN-235), rusfertide 6 of 10 (PTG-300), zoldonrasib 5 of 9 (RMC-9805), calderasib 15 of 18 (MK-1084), cemdisiran 15 of 16 (ALN-CC5). For icotrokinra, rusfertide, cemdisiran and zoldonrasib the drug's first trial is among the missing. If the Thesaurus doesn't have a code name either, say so and look at the other names that the registry's own trials state for the drug.
- KRAS, KIT and MET against lists checked by hand: how many found, how many wrong, and which way each was found.
- A target whose name is also a word (`KIT`, `MET`) brings no drug that only has the word.
- Recorded replies for zoldonrasib, daraxonrasib, cemdisiran (one active and one retired concept), setidegrasib (two concepts, ASP3082 apart), and a name that isn't there.
- The trial search for zoldonrasib finds at least what it found before; every added trial names the drug under one of the names used. Count both.
- A search that finds nothing says that the Thesaurus was asked.
- The peak memory and the time of `drug get`, before and after.

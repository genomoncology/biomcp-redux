# 1684 — New drugs are found by every name in the NCI Thesaurus

Status: OPEN.

Milestone: 1.1

## Outcome

A person who asks about a new drug finds it by any of its names, code names included, and reads what it acts on, from the NCI Thesaurus. A trial search for that drug uses those names too.

## Why

New drugs are in the NCI Thesaurus before other sources have them. Zoldonrasib isn't in ChEMBL; the Thesaurus has it as C201828 with the names RMC-9805, RM-036 and others, and a definition: an "orally bioavailable covalent tri-complex inhibitor of the oncogenic KRAS substitution mutation G12D". Of eight new drugs tried on December 28, 2026, all eight were there, and three had a definition.

## The source

- `https://api-evsrest.nci.nih.gov/api/v1`, keyless. The search is `/concept/ncit/search?term=…&include=synonyms,definitions`.
- Terms: "The NCI Thesaurus™ is released under the Creative Commons Attribution 4.0 International license (CC BY 4.0)" (<https://evs.nci.nih.gov/ftp1/NCI_Thesaurus/ThesaurusTermsofUse.htm>). So it is an attribution source.
- The page doesn't speak of names and definitions that other contributors gave. Each carries its `source`: use NCI's own, and look at each other contributor before using theirs.
- No stated rate limit was found. Ask one at a time, and keep replies.
- The version is in the reply's metadata; 26.12b was the latest on December 28, 2026.

## Change

- **From a target to its drugs:** `drug search` with `target: KRAS` answers, where it is refused today. NCI holds this as data, not only in words: zoldonrasib has the parent `KRAS G12D Inhibitor` and the association `Has_Target` to `KRAS NP_004976.2:p.G12D`. Each drug comes with its names, the mutation if NCI names one, the class, and how it was found: by the target field, by the class, or only by the word in the definition. The last kind is marked as weaker.
- **What it can't do is said in the reply:** compared with 111 KRAS drugs checked by hand, NCI had 55 under KRAS and 5 more under the RAS family; most of the others aren't in NCI at all and are known only from their trials. So the reply says that newer drugs may be missing and gives the trial search for the target as its next call.
- **Packed:** a target's drugs can't be asked in one request, so the drugs, their names, classes, targets and NCI's definitions are a packed source like the others, renewed monthly. The flat file (17 MB zipped) has no associations; the OWL file (46 MB zipped) has. Measure the packed size and the memory before choosing.
- `drug search` and `drug get` accept `source: ncit`. A search without a source uses it where it adds a drug that the others don't have.
- The card shows the preferred name, the code, the other names and NCI's definition word for word, with the version. No definition: say so. Nothing is derived from the definition, such as a target field.
- The names go where the other drug names go for a trial search (`crates/biomcp-query/src/drug/name_gather.rs`), under the same rules: an exact match of one drug, and the reply says which names were used and where they come from.
- A term that isn't a drug isn't answered as one. Use the concept's semantic type.

## Not in this ticket

Diseases and biomarkers. The rest of the hierarchy.

## Proof

- Trials found by the name alone, today and after: icotrokinra 4 of 17 (JNJ-77242113, JNJ-2113, PN-235), rusfertide 6 of 10 (PTG-300), zoldonrasib 5 of 9 (RMC-9805), calderasib 15 of 18 (MK-1084), cemdisiran 15 of 16 (ALN-CC5). For icotrokinra, rusfertide, cemdisiran and zoldonrasib the drug's first trial is among the missing. If the Thesaurus doesn't have a code name either, say so and look at the other names that the registry's own trials state for the drug.
- KRAS, KIT and MET against lists checked by hand: how many found, how many wrong, and which way each was found.
- A target whose name is also a word (`KIT`, `MET`) brings no drug that only has the word.
- Recorded replies for zoldonrasib, daraxonrasib, povetacicept, one drug without a definition, an old drug with many names, a name that fits several concepts, and a name that isn't there.
- The trial search for zoldonrasib finds at least what it found before; every added trial names the drug under one of the names used. Count both.
- A search that finds nothing says that the Thesaurus was asked.
- The peak memory and the time of `drug get`, before and after.

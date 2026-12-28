# 1684 — New drugs are found by every name in the NCI Thesaurus

Status: OPEN.

Milestone: next release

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

- `drug search` and `drug get` accept `source: ncit`. A search without a source uses it where it adds a drug that the others don't have.
- The card shows the preferred name, the code, the other names and NCI's definition word for word, with the version. No definition: say so. Nothing is derived from the definition, such as a target field.
- The names go where the other drug names go for a trial search (`crates/biomcp-query/src/drug/name_gather.rs`), under the same rules: an exact match of one drug, and the reply says which names were used and where they come from.
- A term that isn't a drug isn't answered as one. Use the concept's semantic type.

## Not in this ticket

Diseases and biomarkers, the hierarchy, a packed copy.

## Proof

- Recorded replies for zoldonrasib, daraxonrasib, povetacicept, one drug without a definition, an old drug with many names, a name that fits several concepts, and a name that isn't there.
- The trial search for zoldonrasib finds at least what it found before; every added trial names the drug under one of the names used. Count both.
- A search that finds nothing says that the Thesaurus was asked.
- The peak memory and the time of `drug get`, before and after.

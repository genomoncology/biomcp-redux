# 1706 — One call says how far many drugs are

Status: COMPLETE.
Landed: ae47e0102356c88846ba861201ae46ce245aff6a

Milestone: 1.1

## Outcome

One call with up to 20 drugs says for each how far it is in trials, with the trial that shows it.

## Change

- Each drug comes with the other names that the caller knows; ours are added. The names of all are asked in a few grouped searches at the registry, not one search per drug, and each trial is then matched to its drugs. The first 20 groups of the measured script were 293 trials in one reply of 843 KB.
- One row per drug: highest phase of a trial that tests it, trial, link, status, registered sponsor, conditions, number of trials, number open. Each statement has its own trial. A trial of a higher phase whose role isn't settled stays visible beside it. Phase 4 is Phase 4.
- **What "tests it" means** comes from comparing all arms of a trial:
  - in every arm, such as pembrolizumab in NCT07777822: background, not tested;
  - only in the comparator, such as fulzerasib in NCT07601048 (written there as "Fulzerasib Tablets"): compared with;
  - only in experimental arms, alone or added together with others (NCT06252649): tested, and the reply names what was added with it;
  - the only active drug against placebo or no treatment: tested, whatever the arm is called. Ripretinib (NCT03353753) and sunitinib (NCT00075218, written as SU011248);
  - anything else, such as NCT07145450, where every arm is `OTHER`: not settled.
- A drug inside a combination's name (HRS-4642 in NCT07900789) counts only if the arm says so.
- Streamed page by page; only counts and the trials shown are kept in memory.

## Not in this ticket

Approvals for many names in one call. It comes only if the measure still needs it; approvals for several applications in one `get` work today. Ranking, advice.

## Proof

- Each trial named above as a case from its recorded reply.
- The 111 hand-checked KRAS drugs: the highest phase agrees, or each difference is explained from the registry.
- Time, memory and requests of a call with 20 drugs, within the registry's limit and the hosted server's memory.

## Where this stands

`search trial --drug-stages` takes 1 to 20 drugs, each `name|other name`, and answers with one row per drug in `result.drug_stages`. It is an option of its own: `--drugs` is a flag with a published shape, and changing it would break 1687. No existing reply changes.

- **Names** come from the NCI Thesaurus alone (`ncit/batch.rs`), in two requests however many drugs are asked. One SPARQL query finds the concepts that carry an asked name; a second finds their salts. NCI's grouped name search can't do it, since it reads no brands or codes. A concept counts only if NCI or FDA itself gives it the asked name; case, spaces and hyphens aside. The registry is asked for all of them, in the order preferred names, codes, brands, synonyms, and the same list recognizes the drug in a trial that came back. A name of more than 12 words is left out, since the registry refuses the whole request for it. A row lists at most eight names in `names_searched` and says how many more were searched in `more_names_searched`.
- **No entry:** a drug that NCI doesn't have (Trikafta), a biosimilar that it only lists under its reference drug (trastuzumab-dkst), and a code that two drugs share (TG01) are searched by the caller's names, and the row says so and asks for a brand's generic name.
- **Combinations:** the parts come from a written-out name of the caller or NCI, and count when one intervention or one arm holds them all. A name with a product-form word such as liposome isn't taken apart.
- **Arms** (`ctgov/stages/arms.rs`): if a drug is in every arm, whatever else differs is what is studied, so the drug is background beside a comparator and otherwise not settled, unless an all-experimental trial also gives it alone. If nothing else differs, the drug is tested; if the same other drugs are in all arms and one arm is a comparator, it isn't settled.

### Measured on December 31, 2026

- 108 KRAS drugs with a hand-checked phase: 88 agree and 20 differ, the same rows with the same trials as with the earlier name sources. One is higher in the registry (sotorasib, NCT06314763). Twelve keep the hand-checked trial in `unsettled_higher_phase`. Seven academic cell or vaccine entries have no name that a trial lists.
- 40 other drugs in two calls of 20 and one by one: 39 rows are identical. One differs in its counts only, see below.
- 20 KRAS drugs with an empty cache: 6.6 s, 97 MB of memory (debug build), 8,886 characters, 248 trials, no refusal. Before the synonyms were sent it was 7.5 s and 8,711 characters.
- Each alone, both together, and each beside nab-paclitaxel: `trastuzumab emtansine` has 89 trials every time (88 alone before). `trastuzumab deruxtecan` has 136 alone (133 before) and 137 in company. A single drug now finds NCT07950007, NCT06253871 and NCT04301375.

### Open

- `trastuzumab deruxtecan` still has one trial more in company: NCT01042379 writes only "TDXd". The registry reads that as another word than "T-DXd", which is NCI's spelling, while we read both as one name. The caller can add it: `trastuzumab deruxtecan|TDXd`.
- `added_with` shows fragments such as "administered" for `trastuzumab deruxtecan` in NCT06253871, which writes a whole sentence as the name of an intervention. The trial stands in that drug's row only when the search is narrowed to it; without a filter the row rests on NCT06429761.
- `Vivitrol` is a brand of naltrexone at NCI, so its row rests on NCT06809166, which tests naltrexone with bupropion tablets.
- `trastuzumab-dkst` rests on NCT02654119, which gives trastuzumab and lists the biosimilar among 23 other names.
- `Onivyde`, `Marqibo`, `Arikayce` and `infliximab-dyyb` have a lower phase than with the earlier name sources. For the first three the earlier trial gives the plain drug. For the last, NCT02517684 (Phase 4) gives Inflectra, a name the caller must now add.
- NCI took 17 to 21 seconds instead of about 3 for 3 of 33 recorded queries. If it runs out of time, the reply is partial and the rows say that only the caller's names were searched.

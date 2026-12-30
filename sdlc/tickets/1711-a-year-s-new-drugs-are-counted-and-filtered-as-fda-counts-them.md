# 1711 — A year's new drugs are counted and filtered as FDA counts them

Status: COMPLETE.
Landed: c5feb85a8aef1a1de3ffa291b02c2954c8c4100a

Milestone: 1.1

## Outcome

"Which new drugs did FDA approve in this year?" gets the right number and the right rows in one search.

## Why

`search drug --source drugsfda --approved-from 2026 --approved-to 2026 --application-type nda,bla` says: "Of the 140 kept, 48 are new molecular entities, 33 are biologics." 13 of those biologics are Type 1 too. A reader who stops there reports 48. There is no filter, so an agent reads all 140 rows to find them.

Checked on December 29, 2026, against FDA's own list of new drugs of 1985 to 2025 (<https://www.fda.gov/drugs/drug-approvals-and-databases/compilation-cder-new-molecular-entity-nme-drug-and-new-biologic-approvals>): original approvals of class Type 1 or Type 1/4, NDAs and BLAs together, hold 1,341 of its 1,387 drugs in the right year. The yearly number is exact in 16 of 41 years and never off by more than two since 2004. The others are mostly old applications that Drugs@FDA no longer holds, such as Seldane.

## Change

- The sentence counts new drugs as one group: Type 1 and Type 1/4, NDAs and BLAs, with the two parts beside it. Then the other biologics, then the rest. The parts add up to the total.
- A filter on the same search keeps only these. The reply says by which rule, in FDA's words.
- The reply counts applications. FDA counts a drug once even if it has two applications, and the reply says so in half a sentence.
- For years before 2004 the reply says that Drugs@FDA no longer holds some of that time's approvals.

## Not in this ticket

Two more rules, each a ticket of its own afterwards: a row's company is today's holder and not the one that got the approval (Veppanu shows Rigel; FDA's approval letter names Arvinas); the day of the publisher's data stands at the top of the reply.

FDA's list as a source, a count over many years, vaccines and gene therapies (1695). The delay of the publisher.

## Proof

- 1985, 1996, 2018 and 2026: 27, 56, 60 and 62 applications, or the number of the day with the reason. Compare 2018 with FDA's list row by row: what is more, what is missing.
- The three of 2026 that are Type 1/4 are in: Idvynso, Zaynich, Lytenava.
- A biosimilar and a Type 5 are out.
- No field of today's reply goes away or changes its meaning.

## Filter name

Two best candidates, using words FDA uses that a reader without a regulatory handbook understands:

1. `--novel-drugs` / `novel_drugs` (**chosen**): FDA's own public heading for this exact combined set ("Novel Drug Approvals at FDA", covering CDER new molecular entities and new therapeutic biologics). It avoids confusion with "New Drug Application (NDA)" (`--application-type nda`, which includes Type 3 and Type 5 NDAs and excludes BLAs) and with "recently approved" beside `--approved-from`.
2. `--new-drugs` / `new_drugs` (runner-up): plain wording matching "Which new drugs did FDA approve?", but ambiguous beside `--application-type nda` ("New Drug Application") and `--approved-from`.

## Where this stands

- What changes: `drugsfda` reuses `RawApplication::new_molecular()` in one shared NDA/BLA Type 1 or Type 1/4 rule; the approval-window sentence counts new drugs as one group with NDA and BLA parts plus other biologics and the rest summing to the total, states that counts are applications while FDA counts a drug once, and warns on windows before 2004; `--novel-drugs` (`novel_drugs`) filters to the exact same rule in CLI and MCP and states the rule in FDA's words.
- What gets deleted: the NDA-only `Kinds::new_molecular` / all-BLA `Kinds::biologic` split that hid Type 1 BLAs inside the generic biologic count.
- What will prove it: recorded Drugs@FDA cases for 2026, 1985-11 and Incyte fail on main and pass on the branch; live/replayed 1985, 1996, 2018 and 2026 runs return 27, 56, 60 and 62 applications; 2018 matches FDA's list row by row; ratchets, compatibility checks, reference pages and drug cases pass.

Live check on 2026-12-30 (openFDA dataset date 2026-12-28): `search drug --source drugsfda --approved-from 2026 --approved-to 2026 --application-type nda,bla` now keeps 142 applications (49 Type 1/1-4 NDAs, 33 BLAs of which 13 are Type 1/1-4, and 60 other NDAs), up from 140 / 48 on 2026-12-29; 49 + 13 = 62 new drugs.

2018 row-by-row comparison against FDA's 1985-2025 compilation (59 drugs across 62 application numbers vs 60 Drugs@FDA Type 1 / Type 1/4 applications): all 59 FDA drugs are present (0 drugs missing); what is more (+1 application) is Nuzyra (omadacycline), which has two Type 1 NDAs (`NDA209816` and `NDA209817`) counted once by FDA; the two companion applications on FDA's sheet outside Type 1 are Diacomit `NDA207223` and Vitrakvi `NDA211710` (both Type 3 alongside their primary Type 1 NDAs `NDA206709` and `NDA210861`).

Places and input forms covered: `crates/biomcp-adapters/src/drugsfda/{map.rs,mod.rs,search.rs,whole.rs}`, `crates/biomcp-query/src/drug/drugsfda/applications.rs`, `crates/biomcp-types/src/drug/{search.rs,fda.rs}`, `crates/biomcp/tests/ratchets/content_types/wrappers.txt`, generated schemas, command reference and Drugs@FDA source cautions (`site/src/data/source-cautions.md`, `site/src/content/docs/...`). Input forms tested: Type 1 NDA, Type 1 BLA, Type 1/4 NDA and BLA (Idvynso, Zaynich, Lytenava, Primaxin), Type 10 NDA (Opzelura), Type 5 NDA and BLA, Type 3, biosimilars (UNKNOWN), approval windows with and without `--application-type`, `--novel-drugs` with `--applicant` (no window), pre-2004 window (`1985-11`), CLI and MCP `drug` tool, and usage refusals (`--novel-drugs` alone or on non-Drugs@FDA source).

### The drug search's help keeps its limit of 9,000 characters

A new option costs about 250 characters. Two lines left the help, because the reply to a search without a match says both word for word (`drug/fda-dsc-research-empty.yaml` now checks them there): that zero matches doesn't prove that FDA issued no safety communication, and the link to FDA's list. Four half sentences that said nothing new left it too.

The website build's js-yaml goes from 4.3.2 to 4.3.3 here, because GHSA-2xrw-5p2q-h55j, published on December 30, stops every landing. Only the reader of mapping keys changed between the two versions.

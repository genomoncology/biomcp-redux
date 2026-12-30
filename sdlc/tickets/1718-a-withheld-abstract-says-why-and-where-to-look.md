# 1718 — A withheld abstract says why and where to look

Status: COMPLETE.
Landed: 981731a69ac9d76796d98c58b0fca074b697c641

## Problem

Two of ten papers of a trial as an ordinary user came back with a title and `text_withheld: disabled`. Nothing says why, or where the numbers could be found. Asking for `text` gives the card again as `complete`; only `--find` and `fulltext` say `partial`.

## Wanted

- The reply says in plain words why the abstract isn't shown (what the licence or the source allows), and links the page where a person can read it.
- When the paper names a trial number, `next` offers the registry's posted results; when it is about a drug with an FDA label, a search in the label.
- Asking for a text that is withheld is never `complete`, whichever way it is asked.
- What we may show doesn't change.

## Proof

PMC13375530 and 41512237 in all three ways of asking, a paper whose abstract is open, and one withheld paper without a trial number.

Milestone: 1.1.

## Where this stands

Explain withheld abstracts and body text on article cards and readers, keep the reading link and offer results for a registered trial named by the citation.
Remove the complete status from withheld cards without changing permissions or discarding any fields.
Replay restricted hosted calls for both IDs, an open paper and a withheld paper without a trial number.

The hosted reader returned a complete card for bare PMC13375530. Bare 41512237 already returned a partial reader result. Both returned partial for --find and fulltext. PubMed lists NCT04457297 and NCT03907488 respectively in ClinicalTrials.gov accessions. Neither citation identifies a verified FDA label. Drug names and chemical indexing alone cannot establish that link.

Scope includes the PubMed citation mapper, article card and reader paths, source notices, the article full text guide and hosted MCP cases. Bare DOI, PMC and preprint readers share the card path. PMID readers can fall back to a card. A reader with a selector reads body metadata without the PubMed citation.

The recorded cases failed on the old citation follow-up and complete status. They now pass, including PMC7573235 (open) and PMC13192331 (withheld, no registered trial in the citation). The hosted captures retain license metadata and filtered citations, with no restricted abstract or body. A partial card names its item status in incomplete so the pointer survives field selection. No verified label reference was available in the records.

The source notice explains the restriction using the existing reply schema. PubMed indexing supplies ClinicalTrials.gov accessions without reading the abstract. No publisher page is requested.

The article rights library test for an explicit part had expected a complete internal response even though the envelope already reported partial. It now requires partial while retaining the identity, refusal and cache checks.

## Review follow-up

Distinguish a removed Abstract or OtherAbstract from an absent one in PubMed XML and a removed abstractText from a missing one in Europe PMC core JSON, including cached reads and DOI, PMC and preprint cards.
Preserve the original next calls and add at most one result call. Group IDs by reason, keep failed checks distinct from refusals and explain the PMC body restriction on fulltext as on the reader.
Prove those distinctions with hosted calls, retained filtered replies, a failed license lookup on an open control and comparisons with 1.0.3.

This touches the article filters, their private cache markers and article mapping, the article query, sections and next calls, hosted cases and article guide. The shared status and field selection rules stay unchanged.

### Restricted hosted comparison with 1.0.3

Both MCP tools (single and typed) ran with `hosted_max_use` set to `restricted`. The three new cases failed before the fix on status, missing navigation and the failed-check message. All seven withheld cases passed after recording filtered replies. Inspection found no restricted abstract or full text in the recordings.

- 41476027, 41658236 and PPR619670 were complete in 1.0.3 and are complete again. They retain the disabled marker without an abstract notice. PPR961556 went from complete to partial with its noncommercial restriction.
- 41461999 went from complete with citations to partial with citations followed by NCT04719832 results. For `42040035 41461999 42153327 fulltext`, both versions returned partial with `article text PMC12107328 --find <text>` and citations first. PMC now describes the commercial reuse requirement in place of the disabled-source message. The source state stays unchanged.
- `41461999 41512237 41461999 42260101` went from complete to partial. One notice names 41461999 and 42260101 in order and another explains the mining terms for 41512237. Both copies of the first card remain.
- With PMC lookup disabled, 42260101 stayed partial with the same abstract. The notice now explains PubMed terms, omitted full article text, no storage and retry. The recorded control uses open 33123537. In 1.0.3 even title-only selection on that failed lookup for 42260101 returned partial. Status still describes the whole card, so title-only 41461999 follows its card from complete to partial.
- Second reads of 42260101 and 41476027 reproduced each first reply byte for byte including fetch times in both versions. The former went from complete to partial and the latter stayed complete. Repeated PPR619670 and PPR961556 also retained their respective states. Older filtered cache entries lack evidence of removal until refreshed.
- Ten CC BY papers replayed byte for byte identically in text and structured content on both tools. The PMIDs were 34972196, 34972190, 34972184, 34972178, 34972172, 34972166, 34972160, 34972154, 34972148 and 34972142.

The 20-paper input was `42153327 41461999 41512237 42260101 41355810 40718898 41694193 42266722 39731468 43153227 42085642 40839197 40322925 41476027 41658236 43245785 43165882 42040035 38078508 13054692`. MCP text grew from 32,109 to 33,288 UTF-8 bytes (single) and 32,149 to 33,368 (typed). Both versions returned partial with identical cards. Twelve disabled markers included two absent abstracts. Nine noncommercial removals and one mining restriction produced two notices. Five unchecked papers kept their abstracts and a separate retry notice.

For PMC13375530 and 41512237, both plain gets went from complete to partial. Bare `article text` went from complete to partial for PMC13375530 and stayed partial for 41512237. Both `--find survival` and `fulltext` stayed partial for each. Live results calls completed for NCT04457297, NCT03907488 and NCT04719832. No publisher pages or FDA label searches were needed.

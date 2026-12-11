# 1485 — HGNC statuses BioMCP doesn't know are kept, not refused

Status: OPEN.

## Outcome

BioMCP keeps an HGNC status it doesn't know, on both a gene and a withdrawn-gene record, as HGNC spells it, instead of refusing the record. Core pins the BioData commit that opened both lists (biodata-public/0050).

## Why

BioData 0050 made `Gene.status` (gene schema /8) and `WithdrawnGene.hgnc_status` (withdrawn-gene /2) optional, with `unlisted_status` and `unlisted_hgnc_status` text fields for statuses outside HGNC's list. Core's HGNC mapping compares against HGNC's literal status text and must fill the new fields instead of refusing a record with an unknown status.

## Starts from

Core's HGNC gene and withdrawn-gene mapping, and the HGNC conversions added in 1452. Re-pin BioData to main after 0050 lands, in Cargo.toml, Cargo.lock and deny.toml. Bump the reply schema majors that embed these records; regenerate the schemas and site pages.

## Keeps

Known statuses read and print exactly as today. Errors stay distinct from unknown-but-kept values.

## Proof

A synthetic HGNC reply with an unlisted status for a gene and for a withdrawn gene: refused on main, kept as text on the branch. Existing HGNC cases pass.

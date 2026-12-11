# 1452 — Gene-section sources get their public conversions

Status: OPEN.

## Outcome

Each gene-section source has a public conversion function that turns the source's raw reply into its BioData record without the fetch layer: ClinGen, GenCC, gnomAD constraint, OncoKB gene, CIViC gene and HGNC withdrawn genes, joining HPA (added in ticket 1446); and the same for family F's HPO, Monarch and WikiPathways (left out of ticket 1448 with reasons in its ticket file; its reviewer judged Monarch's reason the weakest).

## Why

The BioData move decision (`sdlc/decisions/2026-12-09-finish-the-biodata-move-for-1-0.md`) says each family adds one conversion per source, so other programs can build BioData records from the public data. Family D (1446) added only HPA's; its reviewer accepted the reasons and asked for this one follow-up. Those modules build only with the fetch feature, the three file-based sources need the fetch crate's CSV/TSV row parsing shared first, and gnomAD, OncoKB and CIViC share files with families C and I.

## Starts from

- Starts from: `hpa::to_expression` and its example arm and saved-reply test (1446); family C's `gnomad::variant::to_population` and its `#[path]` loading in the adapters' `lib.rs` (1445); the fetch crate's CSV/TSV row parsing. Do it after families C, D and I land, so the shared files are settled.

## Keeps

- Keeps: reply JSON; every source pace and deadline; builds with and without the fetch feature.

## Proof

- Proof: one conversion per listed source, each with an example arm and a test against a saved reply; the no-fetch build and lint; the conversion example tests; the fast check; the docs check.

## Widened 2026-12-10

Families L and M (drug identity and drug regulatory records, tickets 1461 and 1462) also deferred their conversion functions (question 867); add one public conversion per drug source the same way.

## Widened 2026-12-10 (second)

Family L's seven publisher-value fields left on the l_drug_identity pending list by 1461's review (DrugLabel.recent_major_changes, DrugLabel.sections, DrugLabelText.heading, LabelVersionMatch.heading, SubsectionPage.Ambiguous.0, DrugLevelCount.level, DrugRecords.version) move to BioData records here, bringing that list to 0.

## Widened 2026-12-11

- Family J: `VariantHeader.label` (ClinVar's own variant title) moves from the family J pending list to a BioData record, bringing that list to 0 (1459 review).
- AlphaGenome gets a public conversion function that takes both the request BioMCP sent and the streamed reply, since the reply can only be decoded against its request (1459 review).
- Drug names carry their kind (brand, synonym, code) through BioData's DrugCard so the abbreviation rule can tell a brand from an abbreviation (1473 finding: adapters flatten names into alternate_names).

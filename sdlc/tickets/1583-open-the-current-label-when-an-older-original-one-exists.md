# 1583 — Open the current label when an older original one exists

Status: OPEN.

## Outcome

Asking for a drug's label by name opens the current label, not an older one from the original packager.

## Why

On aa6b60a6f, `get drug INFeD label --source openfda-label` opens set 94b01b1e-794b-4bea-8e24-2e54683fc023. The reason line says it won as the only original-packager label of two. The other label under the same name and NDA017441, set 99bf34be-cb8a-46d1-9637-5544dc2da287, is dated 2026-04-15. The question run reports the chosen one as dated 2024-08-02; confirm that date first.

## Starts from

- `crates/biomcp-query/src/drug/label_choice.rs` and the label rule in `release/notes.md`.

## Decisions

- PM decision 2026-12-18: work out from DailyMed which labeler holds the application now. Prefer the application holder's newest label over an older original-packager label for the same application. Keep preferring the holder over repackagers, which was the reason for the rule (ELIQUIS must still read Bristol-Myers Squibb's label).
- If the holder cannot be established and another label for the same application is newer, return `partial` with the newer label's date and read command.

## Keeps

- Results for ELIQUIS, Wegovy, Ozempic, Rybelsus and fluorouracil.

## Proof

- Cases for INFeD and each name in Keeps.

## Defers

- Any other change to the label rule.

## Report

Blocked on live reproduction (no code changed; 0 jobs run). Both stated premises turned out false when reproduced against live openFDA label, DailyMed, Drugs@FDA and openFDA NDC on 2026-12-18:

1. **INFeD (`NDA017441`) already opens the current application holder's label; the 2026-04-15 label is a repackager's copy.**
   - `94b01b1e-794b-4bea-8e24-2e54683fc023` (`Allergan, Inc.`): confirmed `effective_time` `2024-08-02`, version `19`, `is_original_packager: [true]`, `product_ndc: ["0023-6082"]`. Drugs@FDA lists `sponsor_name: "ALLERGAN"`, `openfda.spl_set_id: ["94b01b1e-794b-4bea-8e24-2e54683fc023"]`, and latest approved supplement `SUPPL 181` (approved `2024-08-01`, label PDF `017441s181lbl.pdf` dated `2024-08-02`). openFDA NDC lists `0023-6082` active through `2027-12-31`. DailyMed lists `94b01b1e-794b-4bea-8e24-2e54683fc023` as active/current (`spl_version: 19`, `published_date: May 12, 2025`), matching openFDA version `19`.
   - `99bf34be-cb8a-46d1-9637-5544dc2da287` (`Henry Schein, Inc.`): `effective_time` `2026-04-15`, version `7`, omits `is_original_packager`, and sets `original_packager_product_ndc: ["0023-6082"]` (Allergan's NDC). Its `how_supplied` text states `"Product repackaged by: Henry Schein, Inc., Bastian, VA 24314 From Original Manufacturer/Distributor's NDC and Unit of Sale: NDC 0023-6082-10 ... To Henry Schein Repackaged Product NDC: NDC 0404-9879-02"`. Its clinical text is the same August 2024 revision (`Revised: 08/2024`, `© 2024 AbbVie`, `Distributed By: AbbVie Inc.`), and it omits 10 structured SPL headings present on Allergan's label (`information_for_patients`, `pregnancy`, `pediatric_use`, `pharmacokinetics`, `pharmacodynamics`, `mechanism_of_action`, `storage_and_handling`, `dosage_and_administration_table`, `drug_and_or_laboratory_test_interactions`, `carcinogenesis_and_mutagenesis_and_impairment_of_fertility`).
   - INFeD is therefore the same case as ELIQUIS (`E.R. Squibb` `2026-08-17` vs `RemedyRepack` `2026-12-04`) and JANUVIA (`Merck` `2024-11-14` vs `A-S Medication` `2026`) in `tests/cases/drug/label-holder-choice.yaml`. Preferring `99bf34be` would pick a repackager over the NDA holder.

2. **DailyMed does not publish which labeler holds an FDA application.**
   - DailyMed `spls.json?application_number=NDA017441` lists Henry Schein (`Apr 24, 2026`), Allergan (`May 12, 2025`), and HF Acquisition (`Jan 10, 2025`) with no holder/repackager flag; `spls.json?application_number=NDA202155` (ELIQUIS) lists RemedyRepack (`Dec 09, 2026`), Cardinal Health (`Dec 07, 2026`), and E.R. Squibb (`Nov 12, 2026`) identically. Neither `packaging.json` nor the SPL XML (`<approval><id extension="NDA017441"/>`) identifies the holder versus a repackager.
   - Because DailyMed cannot establish the holder, returning `partial` whenever DailyMed does not name a holder and a newer label exists for the application would turn ELIQUIS, JANUVIA, and INFeD `partial`, breaking the `Keeps` requirement.
   - When two labels under the same application both have `is_original_packager: [true]`, `label_choice.rs` already picks the newest `effective_date`.

Options for PM:
- **Close 1583 (recommended):** INFeD is already choosing the current NDA holder's active label over a repackager's copy; optionally add a recorded INFeD case to `label-holder-choice.yaml`.
- **Rescope 1583 to a real stale-original case:** e.g. return `partial` (or prefer an active non-repackager) only when the chosen `is_original_packager: true` set is archived on DailyMed or when a newer label under the same application has neither `is_original_packager: true` nor `original_packager_product_ndc`, leaving INFeD/ELIQUIS/JANUVIA `complete`.

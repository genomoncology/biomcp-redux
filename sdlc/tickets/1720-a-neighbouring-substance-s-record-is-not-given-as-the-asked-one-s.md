# 1720 — A neighbouring substance's record is not given as the asked one's

Status: COMPLETE.
Landed: 711df86f76adcd114a31dc2b16060ad6c8a28158

Reason: Landed without its code on December 30: the branch had not been pushed

Milestone: 1.1.

## Problem

Some names open a neighbouring substance's interactions and the reply is `complete`. Asked on December 29, 2026; 1.0.3 and the 1.0.4 candidate answer alike:

| `get drug NAME interactions` | Record opened | Interactions |
| --- | --- | --- |
| salicylic acid | Choline salicylate | 218 |
| ferric oxyhydroxide | Iron Dextran | 19 |
| lithium citrate | Lithium carbonate | 642 |
| calcium | Calcium acetate | 83 |
| zinc | Zinc acetate | 100 |

For `calcium` and `zinc` the reply says nothing about it. For the first three a notice names the other record, but not that it is another substance. Copper, magnesium and `SODIUM PHOSPHATE, DIBASIC, ANHYDROUS` (opens the monobasic salt) are of the same kind.

## Outcome

Whoever asks for one substance and gets another one's record is told so at the top, and the status is not `complete`.

## Rules

- A record is the asked substance's own only by the test that ticket 1719 brought in (`aliases/gate/identity.rs`). No second set of rules beside it.
- Another salt of the same active part, such as the two lithium salts, stays shown, with that said. Another substance, such as choline salicylate for salicylic acid, is offered as a call, not given as the answer.
- A bare metal or mineral name lists the salts that the source holds.

## Proof

- The names above as cases, red before.
- The 1,162 ingredient names compared as in 1719: only pairs of this kind change, and each is read by eye.

## After this one

Two more rules on the same data follow as tickets of their own once this has landed: a stronger interaction listed only for one route, and isotopes, live vaccines and bowel preparations.

## Where this stands

- Changes: route DDInter name matching and alias verification through the single identity test in `aliases/gate/identity.rs` (sharing one bare-mineral list with `ddinter`). Non-official aliases that match a DDInter record are checked reciprocally at ChEMBL: the same ChEMBL record opens as before (`cascara sagrada`, `eptacog alfa`, `C1 esterase inhibitor`, `somatropin`, `thyroid`), a distinct ChEMBL record is offered as a substance of its own (`partial`, no `result`), another salt of the same active part or a bare mineral's single ordinary salt stays shown as `partial` with that stated at the top, an uncheckable or unreachable ChEMBL check is offered as `partial` without claiming the substances differ, and other bare metals list the records DDInter holds (`"DDInter has no record named just ..."`).
- Deleted: DDInter's direct bare-mineral salt-strip bypass (`DrugNameMatch::generic_name` on bare minerals), blind `complete` acceptance of non-official synonyms for DDInter interactions in `stated_aliases`, and hardcoded `somatropin`/`thyroid` entries in `alternate()`.
- Proof: red-before-green recorded cases (`tests/cases/drug/neighbouring-substance.yaml`, `tests/cases/drug/neighbouring-salicylic.yaml`) and identity unit tests (`crates/biomcp-query/src/drug/resolve/rules_tests.rs`) covering `salicylic acid` (both live-shaped and Choline-salicylate-only), `ferric oxyhydroxide` (ChEMBL reachable and unreachable HTTP 503), `lithium citrate`, `SODIUM PHOSPHATE, DIBASIC, ANHYDROUS`, `cascara sagrada`, `eptacog alfa`, `somatropin`, `LIPOIC ACID, ALPHA` (uncheckable), `calcium`, `zinc`, `copper`, `magnesium`, `silver`, `lithium`, `lanthanum`, `strontium`, and controls; plus single-worker before/after comparisons against 1.0.4 on the same cache for all 1,162 FDA prescription ingredients, 400 other-name aliases (including the 19 required controls), and 281 multi-ingredient prescription brands (0 diffs).

Live note against `main` before the change: after ticket 1719 landed, `get drug "salicylic acid" interactions` already returns `partial` offering `Salicylic acid (sodium)` and `Salicylic acid (topical)` rather than opening `Choline salicylate`, because DDInter holds those two bracketed forms. All other examples in the table (`ferric oxyhydroxide` -> `Iron Dextran`, `lithium citrate` -> `Lithium carbonate`, `calcium` -> `Calcium acetate`, `zinc` -> `Zinc acetate`, `copper` -> `Copper gluconate`, `magnesium` -> `Magnesium carbonate`, `SODIUM PHOSPHATE, DIBASIC, ANHYDROUS` -> `Sodium phosphate, monobasic`) still return `complete` on `main`, and the underlying non-official synonym bypass still opens `Choline salicylate` as `complete` when no bracketed `Salicylic acid (...)` form is present.

### Changed names across the 1,162 FDA prescription ingredients

Comparing 1.0.4 against this branch on the same cache: 1,153 ingredients are unchanged (every ingredient opening its own record gives the same answer, including `SOMATROPIN` and `THYROID` via the ChEMBL rule), 8 changed status, record, or interaction total, and 1 (`MANGANESE`) changed notice wording only.

- **Another salt of the same active part (1)** — stays shown as `partial` with the substitution stated at the top (`name_resolution.reason` and DDInter notice):
  - `LITHIUM CITRATE`: `complete`, `Lithium carbonate` (642) -> `partial`, `Lithium carbonate` (642); notice: `DDInter has no record for LITHIUM CITRATE; showing Lithium carbonate, another salt of lithium.`
- **Another substance confirmed by ChEMBL (2)** — offered as a runnable `next` call rather than opened (`partial`, no `result`):
  - `FERRIC OXYHYDROXIDE`: `complete`, `Iron Dextran` (19) -> `partial`, no `result`; notice: `DDInter has no record for FERRIC OXYHYDROXIDE. ChEMBL lists Iron Dextran under this name, but it is a substance of its own.`
  - `SODIUM PHOSPHATE, DIBASIC, ANHYDROUS`: `complete`, `Sodium phosphate, monobasic` (11) -> `partial`, no `result`; notice: `DDInter has no record for SODIUM PHOSPHATE, DIBASIC, ANHYDROUS. MyChem lists Sodium phosphate, monobasic under this name, but it is a substance of its own.`
- **Bare metal or mineral name listing records (5)** — returns `partial` with no `result` and lists the records DDInter holds as calls to run instead of picking one (or answering `absent`):
  - `CALCIUM`: `complete`, `Calcium acetate` (83) -> `partial`, no `result`; lists all 10 DDInter calcium salts (`DDInter has no record named just CALCIUM; it holds ...`) and offers the first 5 calls.
  - `COPPER`: `complete`, `Copper gluconate` (20) -> `partial`, no `result`; lists `Copper gluconate` and `Copper oxodotreotide Cu-64` and offers both calls.
  - `MAGNESIUM`: `complete`, `Magnesium carbonate` (197) -> `partial`, no `result`; lists all 8 DDInter magnesium salts and offers the first 5 calls.
  - `ZINC`: `complete`, `Zinc acetate` (100) -> `partial`, no `result`; lists all 4 DDInter zinc salts and offers all 4 calls.
  - `CHROMIUM`: `absent` -> `partial`, no `result`; lists `Chromium picolinate` (`picolinate` is not in `SALT_OR_ESTER_WORDS`, so offered only).
- **Notice wording only (1)** (same `partial` status, omitted `result`, and calls):
  - `MANGANESE`: `partial`, offers `Manganese (chloride)` and `Manganese (sulfate)`; notice updated to `DDInter has no record named just MANGANESE; it holds Manganese (chloride) and Manganese (sulfate).`

### Changed names across the 400 other-name aliases and controls

Comparing 1.0.4 against this branch on the same cache (400 names: cached ChEMBL synonyms of DDInter drugs plus `paracetamol`, `salbutamol`, `adrenaline`, `noradrenaline`, `rifampicin`, `glibenclamide`, `pethidine`, `frusemide`, `lignocaine`, `ciclosporin`, `aciclovir`, `warfarin`, `omeprazole`, `lithium carbonate`, `lithium`, `lanthanum`, `silver`, `strontium`, `antihistamine`, `cascara sagrada`, `eptacog alfa`, `C1 esterase inhibitor`, and others): **394 unchanged** (including `cascara sagrada` -> `Frangula purshiana bark`, `eptacog alfa` -> `Coagulation factor VIIa Recombinant Human`, `C1 esterase inhibitor` -> `Conestat alfa`, all 15 non-mineral controls, and `antihistamine`), **6 changed**:

- **Bare mineral with a single ordinary salt shown as `partial` (1)**:
  - `lithium`: `complete`, `Lithium carbonate` (642) -> `partial`, `Lithium carbonate` (642); notice: `DDInter has no record named just lithium; showing Lithium carbonate, the only lithium salt it holds.`
- **Bare mineral listing records (2)**:
  - `silver`: `complete`, `Silver (topical)` (1) -> `partial`, no `result`; lists `Silver (topical)`, `Silver nitrate (ophthalmic)`, `Silver nitrate (topical)` and `Silver sulfadiazine (topical)` and offers all 4 calls.
  - `strontium`: `absent` -> `partial`, no `result`; lists `Strontium chloride Sr-89` (`Sr-89` is outside `SALT_OR_ESTER_WORDS`, so offered only).
- **Alias whose ChEMBL identity could not be checked (2)** — offered as `partial` without claiming the substances differ:
  - `dibasic calcium phosphate`: `complete`, `Calcium Phosphate` (84) -> `partial`, no `result`; ChEMBL matches two records (`CALCIUM PHOSPHATE, DIBASIC` and `CALCIUM PHOSPHATE, TRIBASIC`) for `Calcium phosphate` without a single preferred/official name match; offers `calcium phosphate`.
  - `LIPOIC ACID, ALPHA`: `complete`, `Lipoic acid` (29) -> `partial`, no `result`; ChEMBL holds 0 exact records for `lipoic acid`; offers `lipoic acid`.
- **Note on `antihistamine`**: unchanged (`partial`, opens `Terfenadine`, 288 interactions; ChEMBL `CHEMBL17157` lists `antihistamine` as a synonym of its preferred name `TERFENADINE`, and MyChem's free-text lookup is truncated).

### What to doubt first

- BioMCP caps `next` disambiguation calls at 5, so bare metals with more than 5 DDInter salts (`CALCIUM` has 10, `MAGNESIUM` has 8, `sodium` has 14, `potassium` has 7) name every record in the notice text but only emit ready-to-run `next` calls for the first 5 alphabetically (`Calcium gluconate` and `Magnesium sulfate`, for example, sit past the 5-call cutoff).
- Bare-mineral listing matches every DDInter title beginning with `"<mineral> "`, which includes radiopharmaceuticals alongside ordinary salts (`Copper oxodotreotide Cu-64` under `COPPER`, `Gallium chloride Ga-67` under `gallium`, `Strontium chloride Sr-89` under `strontium`).
- Cross-salt recognition (`shared_salt_base`) and single-ordinary-salt display (`is_ordinary_salt`) rely on `DrugNameMatch::SALT_OR_ESTER_WORDS` (excluding `sodium` and `ammonium` as active bases); counterions outside that list (such as `picolinate` in `Chromium picolinate` or `hydroxide` in `Aluminum hydroxide`) are offered as calls rather than opened.
- Reciprocal verification reads MyChem's copy of ChEMBL (`chembl_copy`), so when a listed name has zero exact ChEMBL hits (as `lipoic acid`) or two non-official hits without a single preferred/official match (as `Calcium phosphate`), the reply stays `partial` and offers a call instead of asserting sameness or difference.
- `salicylic acid` -> `Choline salicylate` is proved against a synthetic DDInter partition without `Salicylic acid (sodium)` / `Salicylic acid (topical)` because live DDInter already holds both bracketed forms and stops at the family-choices prompt first.
- Bare metals come from the one shared word list, which has no lanthanum, bismuth, gallium, strontium, chromium or manganese. They answer as before this ticket, none with a wrong record. The [table of drug names](../initiatives/drug-names.md) settles them; no word is added here.

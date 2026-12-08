# Drug names: own-name record against main, 2026-12-07

Ticket 1409 makes `get drug NAME` open the MyChem record that carries the asked name as its own name, ahead of records MyChem scores higher but that only match the name as a synonym, a product ingredient or a salt form. This record compares the branch with main over 380 drug names, live.

## How it was run

`python3 scripts/drug_name_compare.py FETCH_HEAD sdlc/records/1409/drug-names.txt` after `git fetch origin main` (main at a476a5837), twice (pm jobs j57385 and j57403); the second run is on the final ranking code and is the one saved. The names are in `sdlc/records/1409/drug-names.txt` and every result line is in `sdlc/records/1409/drug-name-comparison.jsonl`. Both runs changed the same 82 names.

## Why main opened the wrong record

For all four names in the ticket the own-name record was among MyChem's name matches on the first page, with a lower score than a salt or ester:

| Asked | Own-name record: rank, score | Record main opened: rank, score |
| --- | --- | --- |
| `hydrocortisone` | Hydrocortisone: 2nd, 28.28 | Hydrocortisone acetate: 1st, 28.33 |
| `prednisolone` | Prednisolone: 3rd, 29.81 | Prednisolone phosphate: 1st, 30.39 |
| `calcium` | Calcium (the element): 32nd, 22.43 | Calcium chloride: 4th, 23.13, the best-scored match |
| `zinc` | Zinc (the element): 41st, 21.03 | Zinc acetate: 9th, 22.18, the best-scored match |

MyChem has a record named for each element, so neither needed the "several substances share the name" reply.

## The rule

Among the drug records that match the name, the record whose own main name is the asked name goes first, whatever the scores; then the higher MyChem score; then an exact brand before a generic. MyChem pages are read (up to the existing 250-row cap) until an own-name record scores above the last row read, because an own-name record further down would beat any score. When the cap is reached with no such record, the best-scored match opens as on main, and the reply says none of the rows read carries the name as its own.

MyChem files the products of a salt under the base record for some drugs and under the salt record for others, so product names cannot tell which substance the reader meant. The record's own name can.

## Names whose opened record changed

Status never got worse: 350 names are complete on both sides, 4 went from partial to complete, and none went from complete to partial.

### The four ticket names: better

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `hydrocortisone` | Hydrocortisone acetate | Hydrocortisone |
| `prednisolone` | Prednisolone phosphate | Prednisolone |
| `calcium` | Calcium chloride | Calcium |
| `zinc` | Zinc acetate | Zinc |

### Other base names that opened a salt, an ester or another substance: better

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `fluticasone` | Fluticasone propionate | Fluticasone |
| `beclomethasone` | Beclomethasone dipropionate | BECLOMETHASONE |
| `cortisone` | Hydrocortisone | Cortisone |
| `clobetasol` | Clobetasol propionate | Clobetasol |
| `medroxyprogesterone` | Medroxyprogesterone acetate | medroxyprogesterone |
| `megestrol` | Megestrol acetate | Megestrol |
| `magnesium` | Magnesium sulfate | MAGNESIUM |
| `potassium` | Monopotassium phosphate | POTASSIUM |
| `aluminum` | Aluminum chloride | Aluminium |
| `alcohol` | Isopropyl alcohol | Ethanol |
| `vitamin d` | Ergocalciferol | Vitamin D |

`cortisone` opened hydrocortisone on main, and `alcohol` opened isopropyl alcohol. `vitamin d` now opens MyChem's record for vitamin D as a class in place of ergocalciferol (vitamin D2); that record is smaller, but it is the one the name means.

### Ties main left open or settled for the salt: better

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `dilevalol` | DILEVALOL HYDROCHLORIDE | DILEVALOL |
| `tirzepatide` | None | TIRZEPATIDE |
| `dextrose` | Dextrose, unspecified form | DEXTROSE |

All three were partial on main and are complete here.

### Salt and ester names that opened the base record: now open the salt record

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `metformin hydrochloride` | Metformin | METFORMIN HYDROCHLORIDE |
| `morphine sulfate` | Morphine | MORPHINE SULFATE |
| `sertraline hydrochloride` | Sertraline | SERTRALINE HYDROCHLORIDE |
| `amlodipine besylate` | Amlodipine | AMLODIPINE BESYLATE |
| `atorvastatin calcium` | Atorvastatin | ATORVASTATIN CALCIUM |
| `rosuvastatin calcium` | Rosuvastatin | ROSUVASTATIN CALCIUM |
| `metoprolol succinate` | Metoprolol | METOPROLOL SUCCINATE |
| `metoprolol tartrate` | Metoprolol | METOPROLOL TARTRATE |
| `diclofenac sodium` | Diclofenac | DICLOFENAC SODIUM |
| `diclofenac potassium` | Diclofenac | DICLOFENAC POTASSIUM |
| `naproxen sodium` | Naproxen | NAPROXEN SODIUM |
| `warfarin sodium` | Warfarin | WARFARIN SODIUM |
| `levothyroxine sodium` | Levothyroxine | LEVOTHYROXINE SODIUM |
| `clopidogrel bisulfate` | Clopidogrel | CLOPIDOGREL BISULFATE |
| `omeprazole magnesium` | Omeprazole | OMEPRAZOLE MAGNESIUM |
| `esomeprazole magnesium` | Esomeprazole | ESOMEPRAZOLE MAGNESIUM |
| `pantoprazole sodium` | Pantoprazole | PANTOPRAZOLE SODIUM |
| `lidocaine hydrochloride` | Lidocaine | LIDOCAINE HYDROCHLORIDE |
| `diphenhydramine hydrochloride` | Diphenhydramine | DIPHENHYDRAMINE HYDROCHLORIDE |
| `tramadol hydrochloride` | Tramadol | TRAMADOL HYDROCHLORIDE |
| `oxycodone hydrochloride` | Oxycodone | OXYCODONE HYDROCHLORIDE |
| `fentanyl citrate` | Fentanyl | FENTANYL CITRATE |
| `sildenafil citrate` | Sildenafil | SILDENAFIL CITRATE |
| `tamoxifen citrate` | Tamoxifen | TAMOXIFEN CITRATE |
| `erlotinib hydrochloride` | Erlotinib | ERLOTINIB HYDROCHLORIDE |
| `imatinib mesylate` | Imatinib | IMATINIB MESYLATE |
| `sunitinib malate` | Sunitinib | SUNITINIB MALATE |
| `lapatinib ditosylate` | Lapatinib | LAPATINIB DITOSYLATE |
| `sorafenib tosylate` | Sorafenib | SORAFENIB TOSYLATE |
| `doxorubicin hydrochloride` | Doxorubicin | DOXORUBICIN HYDROCHLORIDE |
| `irinotecan hydrochloride` | Irinotecan | IRINOTECAN HYDROCHLORIDE |
| `gemcitabine hydrochloride` | Gemcitabine | GEMCITABINE HYDROCHLORIDE |
| `ondansetron hydrochloride` | Ondansetron | ONDANSETRON HYDROCHLORIDE |
| `valproate sodium` | Valproic acid | VALPROATE SODIUM |
| `divalproex sodium` | Valproic acid | DIVALPROEX SODIUM |
| `penicillin g potassium` | Benzylpenicillin | PENICILLIN G POTASSIUM |
| `ampicillin sodium` | Ampicillin | AMPICILLIN SODIUM |
| `ciprofloxacin hydrochloride` | Ciprofloxacin | CIPROFLOXACIN HYDROCHLORIDE |
| `doxycycline hyclate` | Doxycycline | DOXYCYCLINE HYCLATE |
| `propranolol hydrochloride` | Propranolol | PROPRANOLOL HYDROCHLORIDE |
| `ketamine hydrochloride` | Ketamine | KETAMINE HYDROCHLORIDE |
| `methylphenidate hydrochloride` | Methylphenidate | METHYLPHENIDATE HYDROCHLORIDE |
| `bupropion hydrochloride` | Bupropion | BUPROPION HYDROCHLORIDE |
| `fluoxetine hydrochloride` | Fluoxetine | FLUOXETINE HYDROCHLORIDE |
| `quetiapine fumarate` | Quetiapine | QUETIAPINE FUMARATE |
| `codeine phosphate` | Codeine | CODEINE PHOSPHATE |
| `hydrocortisone sodium succinate` | Hydrocortisone succinate | HYDROCORTISONE SODIUM SUCCINATE |
| `prednisolone sodium phosphate` | Prednisolone phosphate | PREDNISOLONE SODIUM PHOSPHATE |
| `methylprednisolone acetate` | Methylprednisolone | METHYLPREDNISOLONE ACETATE |
| `methylprednisolone sodium succinate` | Methylprednisolone hemisuccinate | METHYLPREDNISOLONE SODIUM SUCCINATE |
| `fludrocortisone acetate` | Fludrocortisone | FLUDROCORTISONE ACETATE |
| `norethindrone acetate` | Norethisterone | NORETHINDRONE ACETATE |
| `ranitidine hydrochloride` | Ranitidine | RANITIDINE HYDROCHLORIDE |
| `methotrexate sodium` | Methotrexate | METHOTREXATE SODIUM |
| `vincristine sulfate` | Vincristine | VINCRISTINE SULFATE |
| `etoposide phosphate` | Etoposide | ETOPOSIDE PHOSPHATE |
| `leucovorin calcium` | Leucovorin | LEUCOVORIN CALCIUM |
| `dopamine hydrochloride` | Dopamine | DOPAMINE HYDROCHLORIDE |
| `atropine sulfate` | Atropine | ATROPINE SULFATE |
| `albuterol sulfate` | Albuterol | ALBUTEROL SULFATE |
| `losartan potassium` | Losartan | LOSARTAN POTASSIUM |

These follow from the same rule and are the change to weigh. On main a name such as `metformin hydrochloride` opened Metformin, because MyChem files products labelled "metformin hydrochloride" under the base record and scores it higher. The branch opens the record named METFORMIN HYDROCHLORIDE and keeps the base as the first next read, with the reason "MyChem scored 1 other drug higher for this name; this record opens because it carries the name as its own, the others as a synonym or a salt form."

Judged better on identity and mixed on content. The reader gets the substance asked for, the same way `dilevalol hydrochloride` and `clomacran phosphate` already do, and a salt name no longer opens the base for some drugs and the salt for others depending on MyChem's scores. The cost is that MyChem's salt records are usually ChEMBL and UNII records without the DrugBank and product rows the base record has; the base stays one step away as a next read.

### Brands that resolve through a labelled salt ingredient: follow the salt

| Asked | main opened | this branch opens |
| --- | --- | --- |
| `Glucophage` | Metformin | METFORMIN HYDROCHLORIDE |
| `Coumadin` | Warfarin | WARFARIN SODIUM |
| `Zofran` | Ondansetron | ONDANSETRON HYDROCHLORIDE |

MyChem lists these brands only as products, whose labelled ingredient is the salt name, so the brand opens what that ingredient name opens. Still a single substance, and the same one the label names, but a reader who expects the base record gets the salt. Brands MyChem lists on the drug record itself are unchanged: Keytruda opens pembrolizumab and Gleevec opens imatinib, and no other brand in the list changed.

## Unchanged, with a new reason

`sodium`, `glucose` and `insulin` have no own-name record in the first 250 MyChem rows. They open the same record as on main (sodium acetate, beta-D-glucose, insulin human) and stay complete, and the reply now says so: "None of the first 250 of 8997 MyChem matches carries this name as its own. This record scored highest (20.79124) of those that carry it as a synonym or a salt form; later matches were not examined." The other matches stay listed as next reads.

## Cost

19 of 380 names read more MyChem rows than on main: `metformin hydrochloride` 50 to 100, `amlodipine besylate` 50 to 100, `metoprolol tartrate` 50 to 112, `diclofenac sodium` 50 to 150, `levothyroxine sodium` 50 to 172, `esomeprazole magnesium` 50 to 122, `pantoprazole sodium` 50 to 52, `tramadol hydrochloride` 50 to 55, `divalproex sodium` 50 to 78, `propranolol hydrochloride` 50 to 91, `Tylenol` 50 to 58, `Glucophage` 50 to 100, `magnesium` 50 to 100, `potassium` 50 to 150, `sodium` 50 to 250, `glucose` 50 to 250, `insulin` 50 to 250, `atropine sulfate` 50 to 65, `losartan potassium` 50 to 65. Every other name reads the same rows.

## Not caused by this change

22 names, mostly antibodies (trastuzumab, nivolumab, Herceptin, Opdivo and others), are partial on main and on the branch alike, with the MyChem source failed and the ChEMBL record opened. `STI571` is absent, `BMS-936558` fails, and `RG7204` and `JNJ-54767414` are refused as usage errors on both sides.

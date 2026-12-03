---
title: biomcp search trial
description: "The BioMCP 1.0.0 command biomcp search trial: Finds clinical
  trials in ClinicalTrials.gov, the default, or NCI, by condition, drug, gene,
  location and more."
goal: Look up the arguments, sections and examples of biomcp search trial.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search trial
kind: reference
verified: 2026-12-03
---

`biomcp search trial` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds clinical trials in ClinicalTrials.gov, the default, or NCI, by condition, drug, gene, location and more. This page lists its arguments, examples and reply.

The program's help describes it:

> Search clinical trials. Sources: ctgov, nci.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp search trial [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--acronym` | string | no |  |  | Acronym. ClinicalTrials.gov only: search the registry acronym field. Value form: string; example: --acronym SURMOUNT. |
| `--age` | integer | no | min 0 |  | Age in years. ClinicalTrials.gov only; unstated source bounds count as no limit. Value form: integer; example: --age 18. |
| `--arms-for` | string | no |  |  | Arms. ClinicalTrials.gov only. Exact intervention name or alias, ignoring case. Value form: string; example: --arms-for MK-3475. |
| `--biomarker-code` | string | no |  |  | NCIt code. NCI only: exact biomarker in trial criteria such as C96022 (CD274 Gene, PD-L1). Does not establish positivity or eligibility. Value form: string; example: --biomarker-code C96022. |
| `--biomarker-use` | string | no |  | `inclusion`, `exclusion` | NCI criterion. Filter by NCI's source inclusion or exclusion criterion. Check each result's biomarker entry and reported problems. Value form: string; example: --biomarker-use inclusion. |
| `--condition` | array | no | max 5 |  | Disease; NCI needs NCIt. Conditions joined with OR. NCI needs NCIt codes such as C3224 (melanoma); use --condition-id for MONDO or DOID identifiers. Value form: repeatable values (repeat the flag); example: --condition melanoma. |
| `--condition-id` | string | no |  |  | Condition ID. MyDisease resolves exact MONDO or DOID CURIEs. NCI also takes codes such as NCIT:C3224 (melanoma). Value form: string; example: --condition-id NCIT:C3224. |
| `--count-only` | boolean | no |  |  | Total. Source total only; no returned study rows. Value form: boolean; example: --count-only. |
| `--country` | array | no | max 5 | `Afghanistan`, `Aland Islands`, `Albania`, `Algeria`, `American Samoa`, `Andorra`, `Angola`, `Anguilla`, `Antarctica`, `Antigua and Barbuda`, `Argentina`, `Armenia`, `Aruba`, `Australia`, `Austria`, `Azerbaijan`, `Bahrain`, `Bangladesh`, `Barbados`, `Belarus`, `Belgium`, `Belize`, `Benin`, `Bermuda`, `Bhutan`, `Bolivia`, `Bonaire, Saint Eustatius and Saba `, `Bosnia and Herzegovina`, `Botswana`, `Brazil`, `Brunei`, `Bulgaria`, `Burkina Faso`, `Burma`, `Burundi`, `Cabo Verde`, `Cambodia`, `Cameroon`, `Canada`, `Cayman Islands`, `Central African Republic`, `Chad`, `Chile`, `China`, `Christmas Island`, `Colombia`, `Comoros`, `Costa Rica`, `Croatia`, `Cuba`, `Curacao`, `Cyprus`, `Czechia`, `Côte d’Ivoire`, `Democratic Republic of the Congo`, `Denmark`, `Djibouti`, `Dominica`, `Dominican Republic`, `Ecuador`, `Egypt`, `El Salvador`, `Equatorial Guinea`, `Eritrea`, `Estonia`, `Eswatini`, `Ethiopia`, `Faroe Islands`, `Federal Republic of Yugoslavia`, `Fiji`, `Finland`, `France`, `French Guiana`, `French Polynesia`, `French Southern and Antarctic Lands`, `Gabon`, `Georgia`, `Germany`, `Ghana`, `Gibraltar`, `Greece`, `Greenland`, `Grenada`, `Guadeloupe`, `Guam`, `Guatemala`, `Guinea`, `Guinea-Bissau`, `Guyana`, `Haiti`, `Holy See`, `Honduras`, `Hong Kong`, `Hungary`, `Iceland`, `India`, `Indonesia`, `Iran`, `Iraq`, `Ireland`, `Israel`, `Italy`, `Jamaica`, `Japan`, `Jersey`, `Jordan`, `Kazakhstan`, `Kenya`, `Kiribati`, `Kosovo`, `Kuwait`, `Kyrgyzstan`, `Laos`, `Latvia`, `Lebanon`, `Lesotho`, `Liberia`, `Libya`, `Liechtenstein`, `Lithuania`, `Luxembourg`, `Macau`, `Madagascar`, `Malawi`, `Malaysia`, `Maldives`, `Mali`, `Malta`, `Martinique`, `Mauritania`, `Mauritius`, `Mayotte`, `Mexico`, `Micronesia`, `Moldova`, `Monaco`, `Mongolia`, `Montenegro`, `Montserrat`, `Morocco`, `Mozambique`, `Namibia`, `Nepal`, `Netherlands`, `Netherlands Antilles`, `New Caledonia`, `New Zealand`, `Nicaragua`, `Niger`, `Nigeria`, `Niue`, `North Korea`, `North Macedonia`, `Northern Mariana Islands`, `Norway`, `Oman`, `Pakistan`, `Palestinian Territories`, `Panama`, `Papua New Guinea`, `Paraguay`, `Peru`, `Philippines`, `Poland`, `Portugal`, `Puerto Rico`, `Qatar`, `Republic of the Congo`, `Reunion`, `Romania`, `Russia`, `Rwanda`, `Saint Kitts and Nevis`, `Saint Lucia`, `Saint Martin`, `Saint Vincent and the Grenadines`, `Samoa`, `San Marino`, `Saudi Arabia`, `Senegal`, `Serbia`, `Serbia and Montenegro`, `Seychelles`, `Sierra Leone`, `Singapore`, `Slovakia`, `Slovenia`, `Solomon Islands`, `Somalia`, `South Africa`, `South Korea`, `South Sudan`, `Spain`, `Sri Lanka`, `Sudan`, `Suriname`, `Sweden`, `Switzerland`, `Syria`, `Taiwan`, `Tajikistan`, `Tanzania`, `Thailand`, `The Bahamas`, `The Gambia`, `Timor-Leste`, `Togo`, `Trinidad and Tobago`, `Tunisia`, `Turkey (Türkiye)`, `Turkmenistan`, `Uganda`, `Ukraine`, `United Arab Emirates`, `United Kingdom`, `United States`, `United States Minor Outlying Islands`, `Uruguay`, `Uzbekistan`, `Vanuatu`, `Venezuela`, `Vietnam`, `Virgin Islands`, `Yemen`, `Zambia`, `Zimbabwe` | Country label. Exact ClinicalTrials.gov country label; repeat for OR. Trials must list a site in a named country. NCI uses its source country filter. Value form: repeatable values (repeat the flag); example: --country 'United States'. |
| `--criteria` | string | no |  |  | Criteria text. ClinicalTrials.gov only: search registry eligibility text with other variant spellings; no eligibility judgment. Value form: string; example: --criteria 'exact criteria'. |
| `--distance` | string | no |  |  | Radius. ClinicalTrials.gov only: supply units (mi or km). Value form: string; example: --distance 50mi. |
| `--exact-condition` | boolean | no |  |  | Exact condition. ClinicalTrials.gov matches registered condition phrases case-sensitively. Support is partial. Value form: boolean; example: --exact-condition. |
| `--exact-term` | boolean | no |  |  | Exact terms. Search typed drug names and variant text as written, without other names or spellings. Value form: boolean; example: --exact-term. |
| `--facility` | string | no |  |  | Facility. Facility phrase; ClinicalTrials.gov broadens after zero exact matches. NCI matches exact names. Cannot combine with radius. Value form: string; example: --facility 'Dana-Farber Cancer Institute'. |
| `--gene` | string | no |  |  | Gene symbol/ID. ClinicalTrials.gov only: resolve one checked gene for registry text discovery; no eligibility judgment. Value form: string; example: --gene BRAF. |
| `--has-results` | boolean | no |  |  | Posted results. ClinicalTrials.gov only: require posted source results. Each row carries has_results. Value form: boolean; example: --has-results. |
| `--id` | string | no |  |  | NCT ID. ClinicalTrials.gov only: exact ID, combined with other filters. Value form: string; example: --id NCT06952504. |
| `--intervention` | array | no | max 5 |  | Intervention. ClinicalTrials.gov only: repeat to join alternatives with OR. Value form: repeatable values (repeat the flag); example: --intervention pembrolizumab. |
| `--keyword` | array | no | max 5 |  | Text; OR. Repeat for ClinicalTrials.gov general text alternatives joined with OR; different filters combine with AND. NCI accepts one keyword. Value form: repeatable values (repeat the flag); example: --keyword survival. |
| `--lat` | string | no |  |  | Latitude. ClinicalTrials.gov only: radius center latitude in degrees. Value form: string; example: --lat 42.3601. |
| `--limit` | integer | no | min 1, max 100 |  | Page size. Headers per page; NCI applies its own lower publisher limit. Value form: integer; example: --limit 1. |
| `--lon` | string | no |  |  | Longitude. ClinicalTrials.gov only: radius center longitude in degrees. Value form: string; example: --lon -71.0589. |
| `--next-page` | string | no |  |  | Page token. ClinicalTrials.gov: follow the returned token, selectors and offset unchanged; unbound tokens need a fresh first page. Value form: string; example: --next-page &lt;next-page&gt; (syntax; replace the placeholder with your retained value). |
| `--official-title` | string | no |  |  | Official title text. ClinicalTrials.gov only: search the registry official title field. Value form: string; example: --official-title 'Reduction of Morbidity and Mortality'. |
| `--offset` | integer | no | min 0 |  | Rows to skip. Zero-based first row. ClinicalTrials.gov reaches at most 5000 by offset, reading the live registry each time; --next-page goes deeper and keeps pages consistent. Value form: integer; example: --offset 0. |
| `--phase` | string | no |  | `early-1`, `1`, `2`, `3`, `4`, `not-applicable`, `1/2`, `2/3`, `NA`, `0`, `I`, `I_II`, `II`, `II_III`, `III`, `IV` | Source phase. ClinicalTrials.gov: 1–4, early-1, not-applicable, 1/2, 2/3 or PHASE3-style labels. 1–3 include combined phases. NCI: NA, 0, I, I_II, II, II_III, III, IV. Value form: string; example: --phase 3. |
| `--sex` | string | no |  | `ALL`, `FEMALE`, `MALE` | Sex. ClinicalTrials.gov only: registry sex facet. Value form: string; example: --sex ALL. |
| `--site-count` | boolean | no |  |  | Site count. ClinicalTrials.gov only: instead of rows, the --limit facilities in the most matched trials, read over every page; names counted as registered, never merged. Value form: boolean; example: --site-count. |
| `--source` | string | no |  | `ctgov`, `nci` | clinicaltrials/nci. Explicit source; defaults to ClinicalTrials.gov and never falls back. Value form: string; example: --source nci. |
| `--sponsor` | string | no |  |  | Sponsor. ClinicalTrials.gov only. Lead name by default. Zero hits broaden. Rare lead matches may suggest a spelling. Value form: string; example: --sponsor 'M.D. Anderson Cancer Center'. |
| `--sponsor-role` | string | no |  | `lead`, `any` | Sponsor role. ClinicalTrials.gov only: lead (default) or any, which adds collaborators; needs --sponsor. Value form: string; example: --sponsor-role any. |
| `--sponsor-type` | string | no |  | `nih`, `fed`, `industry`, `other` | Funding class. ClinicalTrials.gov only: registry sponsor funding category; use --sponsor for a sponsor name. Value form: string; example: --sponsor-type other. |
| `--status` | string | no |  | `ACTIVE_NOT_RECRUITING`, `COMPLETED`, `ENROLLING_BY_INVITATION`, `NOT_YET_RECRUITING`, `RECRUITING`, `SUSPENDED`, `TERMINATED`, `WITHDRAWN`, `AVAILABLE`, `NO_LONGER_AVAILABLE`, `TEMPORARILY_NOT_AVAILABLE`, `APPROVED_FOR_MARKETING`, `WITHHELD`, `UNKNOWN`, `Active`, `Administratively Complete`, `Approved`, `Closed to Accrual`, `Closed to Accrual and Intervention`, `Complete`, `INACTIVE`, `Enrolling by Invitation`, `Temporarily Closed to Accrual`, `Temporarily Closed to Accrual and Intervention`, `Withdrawn` | Source status. Exact source status. NCI: Active, Administratively Complete, Approved, Closed to Accrual, Closed to Accrual and Intervention, Complete, INACTIVE, Enrolling by Invitation, Temporarily Closed to Accrual, Temporarily Closed to Accrual and Intervention, Withdrawn. ClinicalTrials.gov uses registry labels. Value form: string; example: --status RECRUITING. |
| `--study-type` | string | no |  | `INTERVENTIONAL`, `OBSERVATIONAL`, `EXPANDED_ACCESS` | Study type. ClinicalTrials.gov only: exact registry study type. Value form: string; example: --study-type INTERVENTIONAL. |
| `--updated-since` | string | no |  |  | First date. ClinicalTrials.gov only: first included registry update date. Value form: string; example: --updated-since &lt;updated-since&gt; (syntax; replace the placeholder with your retained value). |
| `--updated-until` | string | no |  |  | Last date. ClinicalTrials.gov only: last included registry update date. Value form: string; example: --updated-until &lt;updated-until&gt; (syntax; replace the placeholder with your retained value). |
| `--variant` | string | no |  |  | Variant text. ClinicalTrials.gov only: general text or criteria, with other spellings, and the codon with --gene; no eligibility judgment. Value form: string; example: --variant V600E. |
| `--why-stopped` | string | no |  |  | Stop words. ClinicalTrials.gov only: keep trials whose registry stop reason contains every word. Each row carries why_stopped. Value form: string; example: --why-stopped enrollment. |
| `query` (position 1) | string | no |  |  | Trial text. ClinicalTrials.gov general text. Total counts its matches. Use --acronym or --official-title to search those fields. Form: search trial QUERY; not --query. |

## Sources

`--source` picks the source to ask: [ctgov](/sources/clinicaltrials-gov/), [nci](/sources/nci/).

## Examples

The program's help gives these examples.

```sh
biomcp search trial --condition melanoma
```

```sh
biomcp search trial --source nci --facility 'Dana-Farber Cancer Institute' \
  --limit 1
```

```sh
biomcp search trial --condition melanoma --intervention pembrolizumab
```

```sh
biomcp search trial --condition melanoma --condition 'lung cancer' \
  --intervention pembrolizumab --intervention nivolumab --keyword survival \
  --keyword 'quality of life' --limit 1
```

```sh
biomcp search trial --acronym SURMOUNT --limit 5 \
  --fields=acronym,official_title,title
```

```sh
biomcp search trial --official-title 'Reduction of Morbidity and Mortality' \
  --limit 5 --fields=official_title
```

```sh
biomcp search trial SURMOUNT --exact-term --limit 50 --fields=nct_id
```

```sh
biomcp search trial --condition melanoma --age 18
```

```sh
biomcp search trial --condition melanoma --lat 42.3601 --lon -71.0589 \
  --distance 50mi
```

```sh
biomcp search trial --condition 'uveal melanoma' --phase 3 --limit 3 \
  --fields phases
```

```sh
biomcp search trial --gene BRAF --limit 4
```

```sh
biomcp search trial --gene BRAF --count-only
```

```sh
biomcp search trial --condition 'pancreatic cancer' --gene KRAS --phase 3 \
  --status RECRUITING
```

```sh
biomcp search trial --condition melanoma --intervention pembrolizumab \
  --format md
```

```sh
biomcp search trial --sponsor 'M.D. Anderson Cancer Center' --limit 1
```

```sh
biomcp search trial --id NCT06952504 --intervention pembrolizumab --exact-term \
  --arms-for MK-3475 --limit 1
```

```sh
biomcp search trial 'preserve query' --id NCT05273554 --sponsor 'MD Anderson' \
  --facility 'MD Anderson' --country 'United States' --phase 1 \
  --criteria 'literal criteria' --status COMPLETED --sex ALL \
  --sponsor-type other --limit 1
```

```sh
biomcp search trial --condition 'Snyder-Robinson syndrome' --exact-condition \
  --limit 1
```

```sh
biomcp search trial --source nci --biomarker-code C96022 --limit 2 \
  --biomarker-use inclusion
```

```sh
biomcp search trial --source nci --condition-id NCIT:C3224 --limit 1
```

```sh
biomcp search trial --condition melanoma --site-count --limit 1
```

```sh
biomcp search trial --sponsor 'Revolution Medicines' --sponsor-role any \
  --condition pancreatic
```

```sh
biomcp search trial --condition melanoma --study-type INTERVENTIONAL
```

```sh
biomcp search trial --gene BRAF --variant V600E --limit 10
```

```sh
biomcp search trial --condition 'pancreatic cancer' --why-stopped enrollment \
  --limit 3
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.nci-trial-page/11`](/reference/schemas/biomcp-nci-trial-page-11/), [`biomcp.trial-page/18`](/reference/schemas/biomcp-trial-page-18/), whose page lists its fields.

## Next

The [trial guide](/user-guide/trial/) shows every trial command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

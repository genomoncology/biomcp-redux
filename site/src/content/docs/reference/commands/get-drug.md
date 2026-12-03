---
title: biomcp get drug
description: "The BioMCP 1.0.0 command biomcp get drug: Reads one drug record by
  its ID in one source, and optionally a section such as its label or
  approvals."
goal: Look up the arguments, sections and examples of biomcp get drug.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get drug
kind: reference
verified: 2026-12-03
---

`biomcp get drug` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads one drug record by its ID in one source, and optionally a section such as its label or approvals. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Get drug or medicine. Sources: chembl, civic, ddinter, drugsfda, ema, fda-drug-recall, fda-dsc, mychem, openfda-label, opentargets, who-eml, who-pq.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get drug [OPTIONS] <input> [section...]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--civic-cursor` | string | no |  |  | CIViC cursor. Continue this drug, profile and collection. Only with --source civic. Value form: string; example: --civic-cursor 0:A2. |
| `--civic-kind` | string | no |  | `evidence`, `assertions` | CIViC collection. Evidence or assertions in this profile. Only with --source civic. Value form: string; example: --civic-kind assertions. |
| `--civic-profile` | integer | no | min 1, max 2147483647 |  | CIViC profile. Selects a molecular profile for this drug. Only with --source civic. Value form: integer; example: --civic-profile 5117. |
| `--decision-from` | string | no |  |  | From YYYY[-MM[-DD]], inclusive. Approvals or label-history. Value form: string; example: --decision-from 2020-08-01; only with --source drugsfda. |
| `--decision-to` | string | no |  |  | To YYYY[-MM[-DD]], inclusive. Approvals or label-history. Value form: string; example: --decision-to 2020-08-31; only with --source drugsfda. |
| `--document-id` | string | no |  |  | Exact approval letter ID. Limits: 25 MiB, 100 pages and 6144 escaped bytes per fragment. Reports scans without text. Only with --source drugsfda. Only with section approvals. Value form: string; example: --document-id 64255. |
| `--every-version` | boolean | no |  |  | Read every version. In order up to the limit, instead of halving. Only with section label-history. Value form: boolean; example: --every-version. |
| `--evidence-level` | array | no |  | `A`, `B`, `C`, `D`, `E` | A–E Source CIViC evidence levels; repeat to include several levels. Only with --source civic on get drug, and the civic section on get variant. Value form: repeatable values (repeat the flag); example: --evidence-level A. |
| `--evidence-significance` | string | no |  | `sensitivityresponse`, `resistance`, `better_outcome`, `poor_outcome`, `positive`, `negative`, `na`, `adverse_response`, `pathogenic`, `likely_pathogenic`, `benign`, `likely_benign`, `uncertain_significance`, `reduced_sensitivity`, `gain_of_function`, `loss_of_function`, `unaltered_function`, `neomorphic`, `unknown`, `dominant_negative`, `predisposition`, `protectiveness`, `oncogenicity`, `likely_oncogenic` | Significance Source CIViC evidence significance, such as resistance or sensitivityresponse. Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-significance resistance. |
| `--evidence-status` | string | no |  | `accepted`, `submitted`, `rejected` | Status Defaults to accepted and submitted. Also filters assertions. Only with --source civic on get drug, and the civic section on get variant. Value form: string; example: --evidence-status submitted. |
| `--find` | array | no | max 5 |  | Exact label text. Repeat for OR. Ignore case and whitespace breaks. History also ignores hyphenation. Label: search all fields if no section. Two excerpts per section, up to five named sections and five SPL sets. Only with section label or label-history. Value form: repeatable values (repeat the flag); example: --find vasculitis. |
| `--label-section` | string | no |  |  | SPL field or section number. Comma-separated. Omit to list fields. Current subsections take :NUMBER or :TITLE, e.g. dosage_and_administration:2.1. warnings_and_precautions reads warnings_and_cautions. For Drugs@FDA history: boxed_warning, indications_and_usage, contraindications, warnings_and_cautions, adverse_reactions, drug_interactions or use_in_specific_populations. Only with section label or label-history. Value form: string; example: --label-section warnings_and_cautions. |
| `--partner` | string | no |  |  | Interaction partner. Keep pairs matching a DDInter ID or full name (any case). Retry missing names with aliases. Only with section interactions. Value form: string; example: --partner DDInter9005; only with --source ddinter. |
| `--product-number` | string | no |  |  | Application product number. Only with --source drugsfda. Only with section approvals. Value form: string; example: --product-number 001. |
| `--section-limit` | integer | no | min 1, max 200 |  | Page size. History: up to 10 PDFs. Max 200: approvals, interactions, label, regulatory, xrefs, essential-medicines, CIViC claims. Else 50. Value form: integer; example: --section-limit 2. |
| `--section-offset` | integer | no | min 0 |  | Zero-based section offset. History needs --every-version or --limit. Value form: integer; example: --section-offset 35. |
| `--source` | string | no |  | `who-pq`, `fda-drug-recall`, `mychem`, `chembl`, `opentargets`, `civic`, `openfda-label`, `drugsfda`, `ema`, `ddinter`, `who-eml`, `fda-dsc` | Omit to infer the source from the section. Identity and mixed sections default to MyChem. Value form: string; example: --source ema. |
| `input` (position 1) | string | yes |  |  | Source ID or full brand or generic name (fda-dsc requires the communication UUID). Keep spaces in WHO references. Exact brands rank first. Drugs@FDA ranks NDA/BLA before ANDA, then earliest approval. EMA uses earliest authorisation. Others use search order. Replies show up to five alternatives and their total. Labels also take application numbers (e.g. NDA216340). Find that UUID with search drug NAME --source fda-dsc. A generic input can match a source name with one trailing salt or ester term: mesylate, hydrochloride, sodium, potassium, calcium, sulfate, maleate, tartrate, citrate, phosphate, acetate, besylate, fumarate, succinate, tosylate, bromide, chloride. Brands identical to their ingredient count as generic. USAN: https://www.ama-assn.org/about/united-states-adopted-names-usan/united-states-adopted-names-naming-guidelines Form: get drug INPUT SECTION...; not --input. |
| `section` (position 2) | array | no |  | `xrefs`, `targets`, `indications`, `civic`, `label`, `approvals`, `label-history`, `regulatory`, `interactions`, `markets`, `essential-medicines` | Source sections. Form: get drug INPUT SECTION...; not --section. |

## Sections

Named disclosures of the selected source, each its own part of one reply; empty means identity only.

| Section | Description |
| --- | --- |
| `xrefs` | Paged identity cross-references and product links. MyChem includes ChEMBL ATC codes. |
| `targets` | Source target and mechanism relations. |
| `indications` | Source indication wording. |
| `civic` | Source CIViC therapy evidence and profile context. |
| `label` | Exact label heading, application numbers and recent major changes. |
| `approvals` | Source application and product history rows. |
| `label-history` | First Drugs@FDA label PDF version with a --find match in --label-section. |
| `regulatory` | Source-scoped regulator events. |
| `interactions` | DDInter partners and levels (default five per page). `levels` counts pairs across all pages. For management and mechanism text, follow `next` to the openFDA drug_interactions label field. |
| `markets` | One row per market (Drugs@FDA, EMA, WHO prequalification). Use --source for one market. |
| `essential-medicines` | eEML listings: core or complementary, section, indication, date added, therapeutic alternatives and Expert Committee text (default five per page). |

## Sources

`--source` picks the source to ask: [who-pq](/sources/who-prequalification/), [fda-drug-recall](/sources/fda-drug-recall/), [mychem](/sources/mychem/), [chembl](/sources/chembl/), [opentargets](/sources/opentargets/), [civic](/sources/civic/), [openfda-label](/sources/openfda/), [drugsfda](/sources/drugsfda/), [ema](/sources/ema/), [ddinter](/sources/ddinter/), [who-eml](/sources/who-eml/), [fda-dsc](/sources/fda-dsc/).

## Examples

The program's help gives these examples.

```sh
biomcp get drug EMEA/H/C/000406 --source ema
```

```sh
biomcp get drug EMEA/H/C/000406 regulatory --source ema
```

```sh
biomcp get drug dolutegravir markets
```

```sh
biomcp get drug NDA208065 label-history --source drugsfda \
  --label-section warnings_and_cautions --find vasculitis
```

```sh
biomcp get drug NDA021588 approvals --source drugsfda --limit 200 \
  --decision-from 2020-08-01 --decision-to 2020-08-31 \
  --fields=application_docs.id,application_docs.type
```

```sh
biomcp get drug NDA021588 approvals --source drugsfda --document-id 64255
```

```sh
biomcp get drug BLA761445 approvals --source drugsfda --product-number 001
```

```sh
biomcp get drug BLA761445 approvals --source drugsfda --section-limit 2
```

```sh
biomcp get drug imatinib indications --source chembl --section-limit 2 \
  --section-offset 35
```

```sh
biomcp get drug 138 civic --source civic --section-limit 200 \
  --evidence-status submitted --civic-kind assertions --civic-profile 5117
```

```sh
biomcp get drug 5 civic --source civic --civic-kind evidence \
  --section-limit 200 --evidence-level A --evidence-status accepted
```

```sh
biomcp get drug 5 civic --source civic --civic-kind evidence --section-limit 2 \
  --evidence-level B --evidence-level A --evidence-level A \
  --evidence-status accepted --civic-cursor 0:A2
```

```sh
biomcp get drug 5 civic --source civic --civic-kind evidence --section-limit 2 \
  --evidence-significance resistance
```

```sh
biomcp get drug DDInter9001 interactions --source ddinter \
  --partner DDInter9005
```

```sh
biomcp get drug DDInter9001 interactions --source ddinter --partner Coumadin \
  --disable-sources openfda-label,chembl
```

```sh
biomcp get drug DDInter9001 interactions --source ddinter --section-limit 1 \
  --section-offset 1 --fresh
```

```sh
biomcp get drug EMEA/H/C/005248 regulatory --source ema --format md
```

```sh
biomcp get drug NDA213721 label-history --label-section indications_and_usage \
  --source drugsfda --find 'lung cancer' --every-version
```

```sh
biomcp get drug NDA214012 label-history --label-section 1 \
  --find 'late witness' --limit 1 --offset 2
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.drug-approvals/9`](/reference/schemas/biomcp-drug-approvals-9/), [`biomcp.drug-card/7`](/reference/schemas/biomcp-drug-card-7/), [`biomcp.drug-civic/12`](/reference/schemas/biomcp-drug-civic-12/), [`biomcp.drug-essential-medicines/1`](/reference/schemas/biomcp-drug-essential-medicines-1/), [`biomcp.drug-indications/10`](/reference/schemas/biomcp-drug-indications-10/), [`biomcp.drug-interactions/9`](/reference/schemas/biomcp-drug-interactions-9/), [`biomcp.drug-label-history/1`](/reference/schemas/biomcp-drug-label-history-1/), [`biomcp.drug-label/8`](/reference/schemas/biomcp-drug-label-8/), [`biomcp.drug-markets/2`](/reference/schemas/biomcp-drug-markets-2/), [`biomcp.drug-recall-card/4`](/reference/schemas/biomcp-drug-recall-card-4/), [`biomcp.drug-regulatory/8`](/reference/schemas/biomcp-drug-regulatory-8/), [`biomcp.drug-safety-communication/1`](/reference/schemas/biomcp-drug-safety-communication-1/), [`biomcp.drug-sections/3`](/reference/schemas/biomcp-drug-sections-3/), [`biomcp.drug-targets/9`](/reference/schemas/biomcp-drug-targets-9/), [`biomcp.drug-who-card/4`](/reference/schemas/biomcp-drug-who-card-4/), [`biomcp.drug-xrefs/6`](/reference/schemas/biomcp-drug-xrefs-6/), whose page lists its fields.

## Next

The [drug guide](/user-guide/drug/) shows every drug command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

---
title: biomcp search diagnostic
description: "The BioMCP 1.0.0 command biomcp search diagnostic: Finds
  diagnostic tests in one source, such as GTR, the FDA companion diagnostic list
  or WHO's prequalified tests."
goal: Look up the arguments, sections and examples of biomcp search diagnostic.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search diagnostic
kind: reference
verified: 2026-12-03
---

`biomcp search diagnostic` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds diagnostic tests in one source, such as GTR, the FDA companion diagnostic list or WHO's prequalified tests. This page lists its arguments, examples and reply.

The program's help describes it:

> Search diagnostic laboratory tests and devices. FDA CDx rows of both tables start with row_date, diagnostic, indication, device and drug; individual-table rows add biomarker and biomarker_details. Sources: fda-510k, fda-cdx, fda-device-recall, fda-pma, gtr, who-ivd.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp search diagnostic [OPTIONS]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--aggregate` | string | no |  | `product-code` | Count by product code. Also counts every matching record by FDA product code, up to openFDA's 1,000 codes, and says whether the counts sum to the total; fda-510k only, first page. Value form: string; example: --aggregate product-code; only with --source fda-510k. |
| `--biomarker` | string | no |  |  | Biomarker name in a cell. Whole name in the individual table's biomarker cell, any case, surrounding spaces ignored: PIK3CA matches "PIK3CA, AKT1, and PTEN", not PIK3CA2. A cell naming it only as "Not NAME", such as "Not MSI-High", is returned with biomarker_negated: true, kept whatever --fields names. The group table is not searched; problems name it as filter.unsupported. Value form: string; example: --biomarker KRAS; only with --source fda-cdx. |
| `--bundle-revision` | string | no |  |  | Stored [bundle](/local-data/) revision. Immutable stored bundle revision retained by a continuation. Value form: string; example: --bundle-revision sha256:3eb93d3ba1a08b508955b0699d32042584fd8e0c805c72f7eeb470ef04ba959a. |
| `--classification` | string | no |  | `Class I`, `Class II`, `Class III` | FDA recall class. Source enforcement classification; FDA device recalls only. Selects enforcement records, which carry no product code. Value form: string; example: --classification 'Class I'; only with --source fda-device-recall. |
| `--classification-name` | string | no |  |  | FDA classification name phrase. Phrase in openFDA's 510(k) openfda.device_name, FDA's name for the product code's device type, not the submitted device_name --name matches; 510(k) only. Value form: string; example: --classification-name cell-free; only with --source fda-510k. |
| `--condition` | string | no |  |  | Condition name text. Text in GTR condition_identifiers, the test's condition names, matched like the GTR --name. Value form: string; example: --condition 'non-small cell'; only with --source gtr. |
| `--condition-id` | string | no |  |  | Exact MedGen:CUI. Exact MedGen:CUI identifier only; with a gene, tests that list both. Value form: string; example: --condition-id MedGen:C2676676; only with --source gtr. |
| `--date-from` | string | no |  |  | First row date, YYYY-MM-DD. Inclusive newest date in an FDA companion row's device cell; fda-cdx only. Undated rows are left out and named in problems. Value form: string; example: --date-from 2026-07-01; only with --source fda-cdx. |
| `--date-to` | string | no |  |  | Last row date, YYYY-MM-DD. Inclusive newest date in an FDA companion row's device cell; fda-cdx only. Value form: string; example: --date-to 2026-07-31; only with --source fda-cdx. |
| `--decision-from` | string | no |  |  | First date, YYYY-MM-DD. Inclusive source decision date, YYYY-MM-DD; PMA and 510(k) only. Value form: string; example: --decision-from 2017-11-30; only with --source fda-pma or fda-510k. |
| `--decision-to` | string | no |  |  | Last date, YYYY-MM-DD. Inclusive source decision date, YYYY-MM-DD; PMA and 510(k) only. Value form: string; example: --decision-to 2017-11-30; only with --source fda-pma or fda-510k. |
| `--device-id` | string | no |  |  | PMA or K identifier. Exact PMA application, application/supplement or source K identity. Value form: string; example: --device-id P200010/S026; only with --source fda-cdx. |
| `--drug-application` | string | no |  |  | NDA/BLA application. Cell-owned typed NDA/BLA application. Value form: string; example: --drug-application NDA208065; only with --source fda-cdx. |
| `--firm` | string | no |  |  | Recall firm phrase. The drug recall search's name for --manufacturer on FDA device recalls: the same recalling_firm phrase; fda-device-recall only. Value form: string; example: --firm Abbott; only with --source fda-device-recall. |
| `--gene` | string | no |  |  | Exact gene symbol. Exact source gene_symbol field, without alias expansion. Value form: string; example: --gene BRCA1; only with --source gtr. |
| `--gene-id` | string | no |  |  | Exact NCBI GeneID. Exact source GeneID, exclusive with gene symbol. Value form: string; example: --gene-id 1956; only with --source gtr. |
| `--initiated-from` | string | no |  |  | First date, YYYY-MM-DD. Inclusive initiation date, YYYY-MM-DD; FDA device recalls only. Value form: string; example: --initiated-from 2024-01-01; only with --source fda-device-recall. |
| `--initiated-to` | string | no |  |  | Last date, YYYY-MM-DD. Inclusive initiation date, YYYY-MM-DD; FDA device recalls only. Value form: string; example: --initiated-to 2024-12-31; only with --source fda-device-recall. |
| `--intended-use` | string | no |  |  | Intended-use phrase. Phrase in FDA PMA ao_statement, the approval order's intended use; PMA only, as openFDA 510(k) has no intended-use text. Value form: string; example: --intended-use cell-free; only with --source fda-pma. |
| `--limit` | integer | no | min 1, max 50 |  | Five results by default; at most fifty source rows or product headers. Value form: integer; example: --limit 50. |
| `--manufacturer` | string | no |  |  | Manufacturer phrase. WHO manufacturer words, source FDA applicant (PMA/510(k)) or recalling_firm phrase. Value form: string; example: --manufacturer 'Synthetic maker'; only with --source who-ivd, fda-pma, fda-510k or fda-device-recall. |
| `--marker` | string | no |  |  | WHO marker phrase. Exact whole-word phrase in WHO's Pathogen/Disease/Marker cell. WHO rows carry prequalification_year. Value form: string; example: --marker HIV; only with --source who-ivd. |
| `--name` | string | no |  |  | Source test or device name. Phrase in PMA trade_name, 510(k) device_name or recall product_description; text in GTR lab_test_name, ignoring letter case; hyphens and spaces in your text are optional. FDA CDx: whole name, any case, in a row's diagnostic or drug cell; name_match says which. Value form: string; example: --name 'FoundationOne CDx'; only with --source gtr, fda-pma, fda-510k, fda-device-recall or fda-cdx. |
| `--offset` | integer | no | min 0 |  | Zero-based source result offset. Value form: integer; example: --offset 5. |
| `--prequalified-from` | string | no |  |  | WHO IVD year. First prequalification year included, YYYY; WHO publishes only the year. Value form: string; example: --prequalified-from 2023; only with --source who-ivd. |
| `--prequalified-to` | string | no |  |  | WHO IVD year. Last prequalification year included, YYYY; WHO publishes only the year. Value form: string; example: --prequalified-to 2023; only with --source who-ivd. |
| `--product-code` | string | no |  |  | FDA product code. Exact source FDA product code; PMA, 510(k) and device recalls only. Value form: string; example: --product-code ABC; only with --source fda-pma, fda-510k or fda-device-recall. |
| `--regimen-partner` | string | no |  |  | FDA CDx regimen partner. Whole trade or generic name after FDA's combination wording. Rows label matches in matched. Value form: string; example: --regimen-partner PALBOCICLIB; only with --source fda-cdx. |
| `--sort` | string | no |  | `date` | Row order. Newest row date first over all matching rows, not one page; fda-cdx only. Without it rows keep FDA's order. Value form: string; example: --sort date; only with --source fda-cdx. |
| `--source` | string | yes |  | `gtr`, `fda-cdx`, `fda-pma`, `fda-510k`, `who-ivd`, `fda-device-recall` | Source diagnostic source. Explicit source GTR, WHO IVD, FDA PMA, 510(k), companion or medical device recall discovery. Value form: string; example: --source fda-device-recall. |
| `--type` | string | no |  | `Clinical`, `Research`, `Clinical microbial` | Source test_type. Exact source test_type value. Value form: string; example: --type Research; only with --source gtr. |

## Sources

`--source` picks the source to ask: [gtr](/sources/gtr/), [fda-cdx](/sources/fda-cdx/), [fda-pma](/sources/fda-pma/), [fda-510k](/sources/fda-510k/), [who-ivd](/sources/who-ivd/), [fda-device-recall](/sources/fda-device-recall/).

## Examples

The program's help gives these examples.

```sh
biomcp search diagnostic --source fda-device-recall \
  --manufacturer 'Synthetic maker'
```

```sh
biomcp search diagnostic --source fda-device-recall --product-code ABC
```

```sh
biomcp search diagnostic --source fda-device-recall \
  --manufacturer 'Failing join'
```

```sh
biomcp search diagnostic --source gtr --gene BRCA1
```

```sh
biomcp search diagnostic --source gtr --condition-id MedGen:C2676676
```

```sh
biomcp search diagnostic --source fda-510k --aggregate product-code
```

```sh
biomcp search diagnostic --source fda-cdx --drug-application NDA208065 \
  --limit 50
```

```sh
biomcp search diagnostic --source fda-pma --name 'FoundationOne CDx'
```

```sh
biomcp search diagnostic --source fda-pma --manufacturer 'Foundation Medicine' \
  --decision-from 2017-11-30 --decision-to 2017-11-30
```

```sh
biomcp search diagnostic --source fda-510k --classification-name cell-free
```

```sh
biomcp search diagnostic --source fda-cdx --regimen-partner PALBOCICLIB
```

```sh
biomcp search diagnostic --source fda-cdx --device-id P200010/S026
```

```sh
biomcp search diagnostic --biomarker KRAS \
  --bundle-revision sha256:3eb93d3ba1a08b508955b0699d32042584fd8e0c805c72f7eeb470ef04ba959a \
  --offset 5 --source fda-cdx
```

```sh
biomcp search diagnostic --source fda-cdx --sort date --limit 3
```

```sh
biomcp search diagnostic --source fda-cdx --date-from 2026-07-01 \
  --date-to 2026-07-31
```

```sh
biomcp search diagnostic --source gtr --gene EGFR --condition 'non-small cell'
```

```sh
biomcp search diagnostic --source gtr --gene-id 1956 \
  --condition-id MedGen:C0007131 --offset 15
```

```sh
biomcp search diagnostic --source gtr --gene BRCA1 --type Research
```

```sh
biomcp search diagnostic --source fda-pma --intended-use cell-free --limit 10
```

```sh
biomcp search diagnostic --source fda-device-recall \
  --initiated-from 2024-01-01 --initiated-to 2024-12-31 --limit 1
```

```sh
biomcp search diagnostic --source fda-cdx --limit 50 --fields=diagnostic,drug
```

```sh
biomcp search diagnostic --source fda-device-recall --manufacturer Remel \
  --classification 'Class I' --limit 3
```

```sh
biomcp search diagnostic --limit 1 --source fda-device-recall --firm Abbott
```

```sh
biomcp search diagnostic --source who-ivd --marker HIV \
  --prequalified-from 2023 --limit 50
```

```sh
biomcp search diagnostic --source who-ivd --prequalified-from 2023 \
  --prequalified-to 2023 --limit 3
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.diagnostic-companion/6`](/reference/schemas/biomcp-diagnostic-companion-6/), [`biomcp.diagnostic-page/7`](/reference/schemas/biomcp-diagnostic-page-7/), whose page lists its fields.

## Next

The [diagnostic guide](/user-guide/diagnostic/) shows every diagnostic command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

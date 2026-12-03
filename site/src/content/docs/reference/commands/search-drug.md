---
title: biomcp search drug
description: "The BioMCP 1.0.0 command biomcp search drug: Finds drugs by name
  in one source."
goal: Look up the arguments, sections and examples of biomcp search drug.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search drug
kind: reference
verified: 2026-12-03
---

`biomcp search drug` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds drugs by name in one source. This page lists its arguments, examples and reply.

The program's help describes it:

> Search drugs and medicines by name, source label indication or mechanism of action. Sources: chembl, civic, ddinter, drugsfda, ema, fda-drug-recall, fda-dsc, fda-safety-signals, fda-withdrawn-approvals, mychem, openfda-label, opentargets, purple-book, who-eml, who-pq.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp search drug [OPTIONS] [query]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--applicant` | string | no |  |  | Case-insensitive sponsor_name prefix. Matches listed sponsors. A drug name narrows results. Value form: string; example: 'ALNYLAM PHARMS INC'; only with --source drugsfda. |
| `--application-type` | array | no |  | `nda`, `anda`, `bla` | Filter by application type. For example, nda,bla excludes generics (ANDA). Value form: repeatable values (repeat the flag); example: nda; only with --source openfda-label. |
| `--approved-from` | string | no |  |  | Earliest original_approval (inclusive, YYYY, YYYY-MM or YYYY-MM-DD). Counts matches in range. Value form: string; example: 2024-01-01; only with --source drugsfda. |
| `--approved-to` | string | no |  |  | Latest original_approval. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD). Value form: string; example: 2023; only with --source drugsfda. |
| `--classification` | string | no |  | `Class I`, `Class II`, `Class III` | FDA recall classification. Value form: string; example: 'Class II'; only with --source fda-drug-recall. |
| `--device` | string | no |  |  | FDA presentation device. Ignores case. Value form: string; example: Autoinjector; only with --source purple-book. |
| `--exact-term` | boolean | no |  |  | Use only typed text. Name widening applies to labels, Drugs@FDA, FDA recalls and safety communications, and EMA. Value form: boolean; example: --exact-term. |
| `--expand-drug-names` | boolean | no |  |  | Accepted for one release. Name widening is already automatic where supported. Value form: boolean; example: --expand-drug-names. |
| `--firm` | string | no |  |  | Exact phrase in the published recall firm name. Value form: string; example: Apotex; only with --source fda-drug-recall. |
| `--indication` | string | no |  |  | Exact Indications and Usage wording. No disease synonyms. Drug names narrow results. Value form: string; example: melanoma; only with --source openfda-label. |
| `--initiated-from` | string | no |  |  | Earliest recall initiation day, inclusive (YYYY-MM-DD). Value form: string; example: 2024-01-01; only with --source fda-drug-recall. |
| `--initiated-to` | string | no |  |  | Latest recall initiation day, inclusive (YYYY-MM-DD). Value form: string; example: 2024-12-31; only with --source fda-drug-recall. |
| `--limit` | integer | no | min 1, max 50 |  | Rows per page. Purple Book product summaries always return the full roster. Value form: integer; example: 1. |
| `--mechanism-of-action` | string | no |  |  | Exact Mechanism of Action wording. No synonyms or drug class inference. Value form: string; example: 'Janus kinase'; only with --source openfda-label. |
| `--name-selector` | string | no |  | `preferred`, `synonym` | ChEMBL name to match. Default: preferred name. Value form: string; example: preferred; only with --source chembl. |
| `--name-snapshot` | string | no |  |  | Reuse the first page’s name token with unchanged filters. Value form: string; example: &lt;name-snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--offset` | integer | no | min 0 |  | Rows to skip. Purple Book applies this only to presentation rows. Value form: integer; example: --offset 1. |
| `--prequalified-from` | string | no |  |  | First WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD). Value form: string; example: 2020; only with --source who-pq. |
| `--prequalified-to` | string | no |  |  | Last WHO prequalification date. Inclusive (YYYY, YYYY-MM or YYYY-MM-DD). Value form: string; example: --prequalified-to 2020; only with --source who-pq. |
| `--presentations` | boolean | no |  |  | Return presentation rows, as do --strength and --device. Value form: boolean; example: --presentations; only with --source purple-book. |
| `--reason` | string | no |  |  | Recall reason phrase. Value form: string; example: 'Lack of Sterility Assurance'; only with --source fda-drug-recall. |
| `--sort` | string | no |  | `newest`, `original-approval` | Drugs@FDA order. newest uses the latest submission status date, including supplements. original-approval uses original_approval. Recent first, then application number, with undated last. Default: FDA order. Value form: string; example: newest; only with --source drugsfda. |
| `--source` | string | no |  | `who-pq`, `fda-drug-recall`, `mychem`, `chembl`, `opentargets`, `civic`, `openfda-label`, `drugsfda`, `ema`, `ddinter`, `who-eml`, `fda-dsc`, `fda-safety-signals`, `fda-withdrawn-approvals`, `purple-book` | Drug source. An empty name search may retry names from other sources. Value form: string; example: ema. |
| `--status` | string | no |  |  | Exact recall status. Value form: string; example: Ongoing; only with --source fda-drug-recall. |
| `--strength` | string | no |  |  | FDA presentation strength. Ignores case and spaces. Value form: string; example: 50MG/ML; only with --source purple-book. |
| `--therapeutic-area` | string | no |  |  | WHO therapeutic area. Match whole words, ignoring case (e.g. Oncology). Value form: string; example: oncology; only with --source who-pq. |
| `query` (position 1) | string | no |  |  | Drug name or text. FDA signals match report text. FDA withdrawals match indications or dates (YYYY, YYYY-MM or YYYY-MM-DD). Optional for safety communications or with recall, WHO, label or applicant filters. Labels and Drugs@FDA try exact names, then words. Labels also search label text. Recall aliases keep display names. Safety communications match titles, linked names and text. Zero matches does not establish that FDA issued no communication about this drug. FDA index: https://www.fda.gov/drugs/drug-safety-and-availability/drug-safety-communications Form: search drug QUERY; not --query. |

## Sources

`--source` picks the source to ask: [who-pq](/sources/who-prequalification/), [fda-drug-recall](/sources/fda-drug-recall/), [mychem](/sources/mychem/), [chembl](/sources/chembl/), [opentargets](/sources/opentargets/), [civic](/sources/civic/), [openfda-label](/sources/openfda/), [drugsfda](/sources/drugsfda/), [ema](/sources/ema/), [ddinter](/sources/ddinter/), [who-eml](/sources/who-eml/), [fda-dsc](/sources/fda-dsc/), [fda-safety-signals](/sources/fda-safety-signals/), [fda-withdrawn-approvals](/sources/fda-withdrawn-approvals/), [purple-book](/sources/purple-book/).

## Examples

The program's help gives these examples.

```sh
biomcp search drug Tibsovo --source ema --limit 1
```

```sh
biomcp search drug Tibsovo --source ema --limit 1 --offset 1 --fresh
```

```sh
biomcp search drug --source drugsfda --applicant 'ALNYLAM PHARMS INC' \
  --limit 2
```

```sh
biomcp search drug --exact-term --limit 1 --source drugsfda 'Keytruda®'
```

```sh
biomcp search drug tofacitinib --source fda-dsc --exact-term --fields drugs
```

```sh
biomcp search drug tofacitinib --source fda-dsc --exact-term --format md
```

```sh
biomcp search drug --indication melanoma --source openfda-label --limit 1
```

```sh
biomcp search drug --source openfda-label kinase \
  --mechanism-of-action 'Janus kinase' --application-type nda --limit 1
```

```sh
biomcp search drug --source fda-drug-recall --firm Apotex --limit 1
```

```sh
biomcp search drug --source fda-drug-recall --status Ongoing \
  --classification 'Class II' --limit 1
```

```sh
biomcp search drug --source fda-drug-recall \
  --reason 'Lack of Sterility Assurance' --limit 1
```

```sh
biomcp search drug --source fda-drug-recall --initiated-from 2024-01-01 \
  --initiated-to 2024-12-31 --limit 1
```

```sh
biomcp search drug Enbrel --source purple-book --presentations
```

```sh
biomcp search drug Inflectra --source purple-book --offline
```

```sh
biomcp search drug BLA103795 --source purple-book --strength 50MG/ML \
  --device Autoinjector --offline
```

```sh
biomcp search drug --source drugsfda --applicant NOVARTIS --sort newest \
  --limit 5
```

```sh
biomcp search drug --source drugsfda --applicant NOVARTIS \
  --sort original-approval --approved-from 2024-01-01
```

```sh
biomcp search drug --source drugsfda --applicant NOVARTIS \
  --sort original-approval --approved-from 2023 --approved-to 2023
```

```sh
biomcp search drug --source who-pq --prequalified-from 2020 \
  --prequalified-to 2020 --limit 50 --offset 0
```

```sh
biomcp search drug --source who-pq --therapeutic-area oncology --limit 50
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.drug-fda-page/8`](/reference/schemas/biomcp-drug-fda-page-8/), [`biomcp.drug-page/8`](/reference/schemas/biomcp-drug-page-8/), [`biomcp.drug-purple-book-page/1`](/reference/schemas/biomcp-drug-purple-book-page-1/), [`biomcp.drug-purple-book-products/1`](/reference/schemas/biomcp-drug-purple-book-products-1/), [`biomcp.drug-recall-page/5`](/reference/schemas/biomcp-drug-recall-page-5/), [`biomcp.drug-safety-communications/1`](/reference/schemas/biomcp-drug-safety-communications-1/), [`biomcp.drug-safety-signal-page/1`](/reference/schemas/biomcp-drug-safety-signal-page-1/), [`biomcp.drug-who-page/6`](/reference/schemas/biomcp-drug-who-page-6/), [`biomcp.drug-withdrawal-page/1`](/reference/schemas/biomcp-drug-withdrawal-page-1/), whose page lists its fields.

## Next

The [drug guide](/user-guide/drug/) shows every drug command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

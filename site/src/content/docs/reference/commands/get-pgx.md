---
title: biomcp get pgx
description: "The BioMCP 1.0.0 command biomcp get pgx: Reads pharmacogenomic
  records from CPIC or ClinPGx, such as guidelines, recommendations or
  annotations."
goal: Look up the arguments, sections and examples of biomcp get pgx.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get pgx
kind: reference
verified: 2026-12-03
---

`biomcp get pgx` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads pharmacogenomic records from CPIC or ClinPGx, such as guidelines, recommendations or annotations. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Get pharmacogenomic evidence and source sections. Sources: clinpgx, cpic.
> Choices ignore case. Replies use listed spelling.
> Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get pgx [OPTIONS] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--annotation-id` | string | no |  |  | Checked ClinPGx accession, never a shared PaId. Value form: string; example: &lt;annotation-id&gt; (syntax; replace the placeholder with your retained value); only with --source clinpgx. |
| `--diplotype` | string | no |  |  | Unchanged declared expression required for the diplotype section only. Value form: string; example: 'c.1905+1G&gt;A (*2A)/Reference'; only with --source cpic. |
| `--drug` | string | no |  |  | Drug name for ClinPGx clinical annotations. Value form: string; example: warfarin; only with --source clinpgx. |
| `--drug-id` | string | no |  |  | Exact published CPIC drug key; recommendations only. Value form: string; example: RxNorm:343047; only with --source cpic. |
| `--gene` | string | no |  |  | Explicit source gene symbol. Value form: string; example: DPYD. |
| `--kind` | string | no |  | `clinical`, `guideline`, `label` | One ClinPGx collection; clinical is the default only on annotations. Value form: string; example: clinical; only with --source clinpgx. |
| `--level` | string | no |  | `1A`, `1B`, `2A`, `2B`, `3`, `4` | Evidence level for ClinPGx clinical annotations. Value form: string; example: 1A; only with --source clinpgx. |
| `--phenotype` | string | no |  |  | Exact CPIC phenotype for the gene, such as Poor Metabolizer; recommendations with --drug-id only. Value form: string; example: 'Poor Metabolizer'; only with --source cpic. |
| `--section-limit` | integer | no | min 1, max 50 |  | Rows per page: three clinical, five elsewhere. Value form: integer; example: 1. |
| `--section-offset` | integer | no | min 0 |  | Offset within the selected section. Value form: integer; example: 0. |
| `--snapshot` | string | no |  |  | Retained collection for local continuation. Value form: string; example: &lt;snapshot&gt; (syntax; replace the placeholder with your retained value); only with --source clinpgx. |
| `--source` | string | yes |  | `cpic`, `clinpgx` | Required source, checked against the section. Value form: string; example: cpic. |
| `section` (position 1) | string | no |  | `recommendations`, `guidelines`, `diplotype`, `annotations` | One named section; omitted means the CPIC gene card… (full rule with the sections). Form: get pgx SECTION; not --section. |

## Sections

One named section; omitted means the CPIC gene card.

| Section | Description |
| --- | --- |
| `recommendations` | Complete source recommendation contexts. |
| `guidelines` | Source guideline references. |
| `diplotype` | Declared source diplotype lookup. |
| `annotations` | One ClinPGx annotation kind. |

## Sources

`--source` picks the source to ask: [cpic](/sources/cpic/), [clinpgx](/sources/pharmgkb/).

## Examples

The program's help gives these examples.

```sh
biomcp get pgx --gene DPYD --source cpic
```

```sh
biomcp get pgx --gene DPYD --source cpic diplotype \
  --diplotype 'c.1905+1G>A (*2A)/Reference'
```

```sh
biomcp get pgx annotations --gene CYP2C9 --source clinpgx --section-limit 1 \
  --level 1A --drug warfarin
```

```sh
biomcp get pgx recommendations --gene UGT1A1 --source cpic \
  --drug-id RxNorm:343047 --section-limit 1
```

```sh
biomcp get pgx recommendations --drug-id RxNorm:32968 --gene CYP2C19 \
  --source cpic --phenotype 'Poor Metabolizer'
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.pgx-annotation/6`](/reference/schemas/biomcp-pgx-annotation-6/), [`biomcp.pgx-annotations/6`](/reference/schemas/biomcp-pgx-annotations-6/), [`biomcp.pgx-card/5`](/reference/schemas/biomcp-pgx-card-5/), [`biomcp.pgx-diplotype/5`](/reference/schemas/biomcp-pgx-diplotype-5/), [`biomcp.pgx-guidelines/5`](/reference/schemas/biomcp-pgx-guidelines-5/), [`biomcp.pgx-recommendations/6`](/reference/schemas/biomcp-pgx-recommendations-6/), whose page lists its fields.

## Next

The [pgx guide](/user-guide/pgx/) shows every pgx command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

---
title: biomcp pathway genes
description: "The BioMCP 1.0.0 command biomcp pathway genes: Lists the genes and
  gene products of one pathway."
goal: Look up the arguments, sections and examples of biomcp pathway genes.
reader: A BioMCP user or agent checking one command
sidebar:
  label: pathway genes
kind: reference
verified: 2026-12-03
---

`biomcp pathway genes` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists the genes and gene products of one pathway. This page lists its arguments, examples and reply.

The program's help describes it:

> List genes in a biological pathway. Sources: reactome, wikipathways.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp pathway genes [OPTIONS] <id> [details]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--gene-products` | boolean | no |  |  | Keep only Reactome gene-product references. The left_out field counts the rest by namespace. WikiPathways already returns distinct HGNC genes. Value form: boolean; example: --gene-products. |
| `--limit` | integer | no | min 1, max 200 |  | Five complete relation rows by default, at most 200. Value form: integer; example: --limit 50. |
| `--offset` | integer | no | min 0 |  | Offset within the retained selected relation. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Immutable relation snapshot. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `id` (position 1) | string | yes |  |  | Checked source-owned human pathway identity. Form: pathway genes ID DETAILS; not --id. |
| `details` (position 2) | string | no |  | `details` | Include every physical entity context for these references; never clips source text. Form: pathway genes ID DETAILS; not --details. |

## Examples

The program's help gives these examples.

```sh
biomcp pathway genes R-HSA-5673001
```

```sh
biomcp pathway genes R-HSA-5673001 details
```

```sh
biomcp pathway genes R-HSA-5693607 --limit 50
```

```sh
biomcp pathway genes R-HSA-5693607 --gene-products --limit 50
```

```sh
biomcp pathway genes R-HSA-5693607 --limit 50 --fields name
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.pathway-genes/10`](/reference/schemas/biomcp-pathway-genes-10/), whose page lists its fields.

## Next

The [pathway guide](/user-guide/pathway/) shows every pathway command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

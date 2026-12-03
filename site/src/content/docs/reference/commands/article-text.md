---
title: biomcp article text
description: "The BioMCP 1.0.0 command biomcp article text: Reads one part of an
  article's full text, finds matching passages, or saves the text as Markdown."
goal: Look up the arguments, sections and examples of biomcp article text.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article text
kind: reference
verified: 2026-12-03
---

`biomcp article text` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads one part of an article's full text, finds matching passages, or saves the text as Markdown. This page lists its arguments, examples and reply.

The program's help describes it:

> Read body text. A bare PMID starts at part 1. Sources: europepmc, pmc-oa, pubmed.
> Options apply to every listed source unless their description restricts them.
> Paging: --offset.

## Usage

```text
biomcp article text [OPTIONS] <input>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--find` | string | no |  |  | Case-insensitive exact text to find. Value form: string; example: --find AXIN2. |
| `--offset` | integer | no | min 0 |  | Number of matching rows already returned. Value form: integer; example: --offset 0. |
| `--part` | integer | no | min 1 |  | One-based body part. Bare PMIDs start at 1. Other IDs default to the abstract card. Value form: integer; example: --part 1. |
| `--replace` | boolean | no |  |  | Replace an existing destination only when explicitly requested with save. Value form: boolean; example: --replace. |
| `--save` | string | no |  |  | Save the whole original document to an explicit file or existing folder. Value form: string; example: --save article-output. |
| `--variant` | string | no |  |  | Explicit checked protein substitution. Value form: string; example: --variant p.V600E. |
| `input` (position 1) | string | yes |  |  | PubMed or PMC identity. DOI selectors are not accepted by the reader. Form: article text INPUT; not --input. |

## Examples

The program's help gives these examples.

```sh
biomcp article text PMC5606870 --find AXIN2
```

```sh
biomcp article text PMC5606870 --part 1
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.article-cards/10`](/reference/schemas/biomcp-article-cards-10/), [`biomcp.article-text/8`](/reference/schemas/biomcp-article-text-8/), whose page lists its fields.

## Next

The [article guide](/user-guide/article/) shows every article command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

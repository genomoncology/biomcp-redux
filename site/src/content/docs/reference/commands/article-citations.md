---
title: biomcp article citations
description: "The BioMCP 1.0.0 command biomcp article citations: Lists the
  papers that cite one PubMed article, a page at a time."
goal: Look up the arguments, sections and examples of biomcp article citations.
reader: A BioMCP user or agent checking one command
sidebar:
  label: article citations
kind: reference
verified: 2026-12-03
---

`biomcp article citations` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It lists the papers that cite one PubMed article, a page at a time. This page lists its arguments, examples and reply.

The program's help describes it:

> List research papers citing an article. Sources: icite, pubmed, semantic-scholar.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp article citations [OPTIONS] <pmid>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--limit` | integer | no | min 1, max 50 |  | Maximum papers on one page. Value form: integer; example: --limit 1. |
| `--offset` | integer | no | min 0 |  | Number of pool items to skip. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Fixed snapshot from an earlier page. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--source` | string | no |  | `icite`, `semantic-scholar` | Graph source; iCite remains the default. iCite lists the most-cited papers first by each row's `cited_by`; Semantic Scholar keeps its own order. Value form: string; example: --source semantic-scholar. |
| `pmid` (position 1) | string | yes |  |  | PMID, PMC or DOI; iCite accepts only a PMID. Form: article citations PMID; not --pmid. |

## Sources

`--source` picks the source to ask: [icite](/sources/icite/), [semantic-scholar](/sources/semantic-scholar/).

## Examples

The program's help gives these examples.

```sh
biomcp article citations 17611497
```

```sh
biomcp article citations 23000897 --source semantic-scholar
```

```sh
biomcp article citations 1111 --limit 1
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.article-edges/12`](/reference/schemas/biomcp-article-edges-12/), whose page lists its fields.

## Next

The [article guide](/user-guide/article/) shows every article command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

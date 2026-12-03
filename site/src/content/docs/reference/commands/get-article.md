---
title: biomcp get article
description: "The BioMCP 1.0.0 command biomcp get article: Reads one to twenty
  articles by PMID, PMCID or DOI, and optionally sections such as the full
  text."
goal: Look up the arguments, sections and examples of biomcp get article.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get article
kind: reference
verified: 2026-12-03
---

`biomcp get article` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads one to twenty articles by PMID, PMCID or DOI, and optionally sections such as the full text. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Get research article details. Sources: europepmc, icite, pmc-oa, pubmed, pubtator, semantic-scholar.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.

## Usage

```text
biomcp get article [OPTIONS] <input...>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--section` | array | no |  | `annotations`, `fulltext`, `supplements`, `tldr`, `citations`, `indexing`, `pdf`, `all` | Requested section words; trailing words and --section share… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section fulltext. |
| `input` (position 1) | array | yes | min 1, max 20 |  | PubMed, PMC or DOI IDs in order. Use spaces or commas. Form: get article INPUT...; not --input. |

## Sections

Requested section words; trailing words and --section share this field.

| Section | Description |
| --- | --- |
| `annotations` | Normalized text-mined entities from PubTator3. |
| `fulltext` | Licensed PMC body outline; license_terms says what the license allows. |
| `supplements` | Supplementary files confirmed by PMC metadata. |
| `tldr` | Machine-written Semantic Scholar summary and counts. |
| `citations` | Citation counts from NIH iCite. |
| `indexing` | MeSH, keywords and author indexing from the citation. |
| `pdf` | Publisher PDF link and license terms, without downloading. |
| `all` | Every landed article section. |

## Examples

The program's help gives these examples.

```sh
biomcp get article 33123537
```

```sh
biomcp get article PPR1295425 fulltext
```

```sh
biomcp get article 28944238 text --format md
```

```sh
biomcp get article 40073356 --section fulltext
```

```sh
biomcp get article 33123537 --fields answer.card
```

```sh
biomcp get article PPR1295425 all --disable-sources semantic-scholar
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.article-cards/10`](/reference/schemas/biomcp-article-cards-10/), whose page lists its fields.

## Next

The [article guide](/user-guide/article/) shows every article command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

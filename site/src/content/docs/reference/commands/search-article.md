---
title: biomcp search article
description: "The BioMCP 1.0.0 command biomcp search article: Finds articles by
  text, gene, disease, drug, variant, author, journal or date."
goal: Look up the arguments, sections and examples of biomcp search article.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search article
kind: reference
verified: 2026-12-03
---

`biomcp search article` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds articles by text, gene, disease, drug, variant, author, journal or date. This page lists its arguments, examples and reply.

The program's help describes it:

> Search research articles and biomedical papers. Sources: europepmc, litsense, litvar, pubmed, pubtator, semantic-scholar.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset.

## Usage

```text
biomcp search article [OPTIONS] [text]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--affiliation` | string | no |  |  | PubMed/Europe PMC affiliation words. PubMed and Europe PMC only: author affiliation words, such as an institution, sent to the source's affiliation field as one phrase. Value form: string; example: --affiliation 'Dana-Farber Cancer Institute'. |
| `--author` | string | no |  |  | PubMed/Europe PMC author words. PubMed and Europe PMC only: author words sent to the source's author field. Value form: string; example: --author Carpten. |
| `--disease` | string | no |  |  | Disease words. Available for command sources except LitVar. Value form: string; example: --disease meningioma. |
| `--drug` | string | no |  |  | Drug words. Available for command sources except LitVar. Value form: string; example: --drug 'drug words'. |
| `--exact-term` | boolean | no |  |  | Search the typed drug term without resolving its other names. Value form: boolean; example: --exact-term. |
| `--exclude-retracted` | boolean | no |  |  | Retraction filter. Include retracted papers by default. Exclusion is supported only by PubMed and Europe PMC. Value form: boolean; example: --exclude-retracted. |
| `--gene` | string | no |  |  | Gene symbol or ID. Gene input; PubMed resolves it through HGNC. Value form: string; example: --gene EGFR. |
| `--include-retracted` | boolean | no |  |  | Same field as --exclude-retracted; sets it to include. Value form: boolean; example: --include-retracted. |
| `--journal` | string | no |  |  | PubMed/Europe PMC journal words. PubMed and Europe PMC only: journal words sent to the source's journal field. Value form: string; example: --journal 'journal words'. |
| `--license-lookup` | boolean | no |  |  | Read licences from Europe PMC. Also ask Europe PMC for each row's licence and open-access flag; slow, often several seconds. Value form: boolean; example: --license-lookup. |
| `--limit` | integer | no | min 1, max 50 |  | Maximum page length. Value form: integer; example: --limit 5. |
| `--no-access-lookup` | boolean | no |  |  | Skip the open-access lookup. Do not ask NCBI which rows are in PubMed Central's open-access subset. Value form: boolean; example: --no-access-lookup. |
| `--no-preprints` | boolean | no |  |  | Exclude preprints. PubMed and Europe PMC only: exclude preprints using the source's own filter. Value form: boolean; example: --no-preprints. |
| `--offset` | integer | no | min 0 |  | Number of pool items to skip. Value form: integer; example: --offset 5. |
| `--open-access` | boolean | no |  |  | Source open access. PubMed, Europe PMC and Semantic Scholar only: require source open access; Semantic Scholar means a public PDF. Value form: boolean; example: --open-access; only with --source pubmed, europepmc or semantic-scholar. |
| `--pool` | string | no |  |  | Stable result snapshot. Stable snapshot from an earlier response. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--query` | string | no |  |  | Alias for positional article text. Value form: string; example: --query &lt;query&gt; (syntax; replace the placeholder with your retained value). |
| `--since` | string | no |  |  | First publication date. PubMed, Europe PMC and Semantic Scholar only: inclusive lower publication-date bound; PubMed matches electronic or print date. Value form: string; example: --since 2024; only with --source pubmed, europepmc or semantic-scholar. |
| `--sort` | string | no |  | `rank`, `date`, `citations` | rank, date or citations. rank (default): source order; several sources take turns; source search cost. date: source search cost; PubMed means date added and Europe PMC means newest first; other sources refuse it. citations: most cited first across the whole pool; adds iCite calls, about 1 s per 1,000 PMIDs. All sources support citations. Value form: string; example: --sort date. |
| `--source` | array | no | min 1 | `pubmed`, `europepmc`, `litvar`, `semantic-scholar`, `litsense`, `pubtator` | Sources; default pubmed. Sources to search in caller order, comma separated. Default: pubmed. Several sources take turns, remove duplicates and show every source rank. pubmed: keywords with PubMed MeSH mapping; dropped words appear as notices. europepmc: words in open full text and preprints; incidental mentions are possible. litvar: exact variant publications; requires --variant and a protein change needs --gene; unresolved inputs return candidates. semantic-scholar: broad discovery; a shared keyless pool may return 429; an optional free key raises the limit. litsense: sentence resemblance, not a match; unrelated hits and timeouts are possible. pubtator: entity and word search including full text; needs the right entity ID; --gene uses HGNC Entrez identity and cannot run without that join. Value form: repeatable values (repeat the flag); example: --source europepmc. |
| `--type` | string | no |  | `trial`, `randomized`, `review`, `systematic-review`, `meta-analysis`, `guideline`, `case-report` | Publication type. PubMed and Europe PMC only: source publication-type filter. Value form: string; example: --type review. |
| `--until` | string | no |  |  | Last publication date. PubMed, Europe PMC and Semantic Scholar only: inclusive upper publication-date bound; PubMed matches electronic or print date. Value form: string; example: --until 2025; only with --source pubmed, europepmc or semantic-scholar. |
| `--variant` | string | no |  |  | Variant words. Value form: string; example: --variant rs121434592. |
| `text` (position 1) | string | no |  |  | Source search words. Words sent to each named source in its default fields; unsupported by LitVar, which requires a variant selector. Form: search article TEXT; not --text. |

## Sources

`--source` picks the source to ask: [pubmed](/sources/pubmed/), [europepmc](/sources/europepmc/), [litvar](/sources/litvar/), [semantic-scholar](/sources/semantic-scholar/), [litsense](/sources/litsense/), [pubtator](/sources/pubtator/).

## Examples

The program's help gives these examples.

```sh
biomcp search article 'AKT1 E17K'
```

```sh
biomcp search article 'KRAS G12C sotorasib' --since 2024 --sort date --limit 5
```

```sh
biomcp search article 'AKT1 E17K' --source europepmc --open-access \
  --no-preprints --exclude-retracted
```

```sh
biomcp search article 'AKT1 E17K' --include-retracted
```

```sh
biomcp search article 'KRAS G12C sotorasib' --since 2024 --sort date --limit 5 \
  --offset 5
```

```sh
biomcp search article AKT1 --author Carpten --source pubmed,europepmc
```

```sh
biomcp search article --variant rs121434592 --source litvar
```

```sh
biomcp search article tebentafusp --source pubmed,europepmc --exact-term \
  --offset 12 --limit 1
```

```sh
biomcp search article 'KRAS G12C' --affiliation 'Dana-Farber Cancer Institute' \
  --since 2023 --until 2025 --exact-term --limit 3
```

```sh
biomcp search article tebentafusp --exact-term --offset 7 --limit 2 \
  --no-access-lookup
```

```sh
biomcp search article tebentafusp --exact-term --offset 7 --limit 2 \
  --license-lookup
```

```sh
biomcp search article --gene EGFR --variant c.2235_2249del --limit 6
```

```sh
biomcp search article words --gene NF2 --variant K322 --disease meningioma \
  --drug 'drug words' --author 'author words' --journal 'journal words' \
  --since 2000 --until 2020 --type review --limit 7
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.article-page/11`](/reference/schemas/biomcp-article-page-11/), whose page lists its fields.

## Next

The [article guide](/user-guide/article/) shows every article command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

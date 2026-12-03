---
title: biomcp get disease
description: "The BioMCP 1.0.0 command biomcp get disease: Reads one disease
  concept or SEER cancer site, and optionally a section such as its genes or
  incidence."
goal: Look up the arguments, sections and examples of biomcp get disease.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get disease
kind: reference
verified: 2026-12-03
---

`biomcp get disease` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads one disease concept or SEER cancer site, and optionally a section such as its genes or incidence. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Get disease details and source statistics. Sources: clingen, gencc, monarch, mydisease, ols, orphadata, seer.
> Choices ignore case. Replies use listed spelling.
> Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get disease [OPTIONS] <id> [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--age-range` | string | no |  |  | Source age-range code. Value form: string; example: 1. |
| `--classification` | string | no |  |  | Exact gene validity classification. Value form: string; example: refuted. |
| `--dataset` | string | no |  |  | Requested dataset code. Value form: string; example: 4. |
| `--interval` | string | no |  |  | Survival interval code. Value form: string; example: 5. |
| `--ontology` | string | no |  | `mondo`, `doid`, `ncit` | OLS ontology. Defaults to the ID’s ontology or MONDO. Value form: string; example: mondo. |
| `--period` | string | no |  |  | Incidence period code. Value form: string; example: --period 5. |
| `--race` | string | no |  |  | Source race code. Value form: string; example: --race 1. |
| `--section-limit` | integer | no | min 1, max 50 |  | Rows per page. Default 5, Monarch genes 2, phenotypes 1. Value form: integer; example: --section-limit 1. |
| `--section-offset` | integer | no | min 0 |  | Row offset. Value form: integer; example: --section-offset 1. |
| `--sex` | string | no |  |  | Source sex code. Value form: string; example: 3. |
| `--source` | string | no |  | `ols`, `mydisease`, `monarch`, `seer`, `orphadata`, `clingen`, `gencc` | Default MyDisease. Gene validity uses both. Value form: string; example: seer. |
| `--source-title-prefix` | boolean | no |  |  | Match publisher titles starting with ID text. Gene validity only. Value form: boolean; example: --source-title-prefix. |
| `--submitter` | string | no |  |  | Exact GenCC submitter or ClinGen panel. Value form: string; example: 'Other Expert Panel'. |
| `id` (position 1) | string | yes |  |  | Disease CURIE, SEER site code or name, or exact curation name. Form: get disease ID SECTION; not --id. |
| `section` (position 2) | string | no |  | `synonyms`, `xrefs`, `hierarchy`, `genes`, `phenotypes`, `incidence`, `survival`, `prevalence`, `gene-validity` | Omit for the card… (full rule with the sections). Form: get disease ID SECTION; not --section. |

## Sections

Omit for the card.

| Section | Description |
| --- | --- |
| `synonyms` | Publisher synonyms. |
| `xrefs` | Source cross-references. Use --source ols for publisher-supplied target URLs. |
| `hierarchy` | Parent terms. |
| `genes` | Includes descendant diseases. |
| `phenotypes` | Includes descendants and negated rows. |
| `incidence` | Incidence by stage. |
| `survival` | Annual survival. |
| `prevalence` | Orphanet prevalence, onset and inheritance. |
| `gene-validity` | ClinGen and GenCC curations. Filters ignore case. |

## Sources

`--source` picks the source to ask: [ols](/sources/ols/), [mydisease](/sources/mydisease/), [monarch](/sources/monarch-initiative/), [seer](/sources/seer/), [orphadata](/sources/orphadata/), [clingen](/sources/clingen/), [gencc](/sources/gencc/).

## Examples

The program's help gives these examples.

```sh
biomcp get disease 47 incidence --source seer --dataset 4 --period 5 \
  --section-limit 1
```

```sh
biomcp get disease 55 survival --source seer --sex 3 --race 1 --age-range 1 \
  --dataset 4 --interval 5 --section-limit 5
```

```sh
biomcp get disease 'Fanconi anemia' gene-validity --source-title-prefix
```

```sh
biomcp get disease 'fAnCoNi ANEMIA' gene-validity --source-title-prefix \
  --limit 2
```

```sh
biomcp get disease 'fAnCoNi ANEMIA' gene-validity --source-title-prefix \
  --offset 2 --fields gene_symbol,assertion
```

```sh
biomcp get disease MONDO:0016248 gene-validity --classification refuted
```

```sh
biomcp get disease 'Fanconi anemia' gene-validity --source clingen \
  --disable-sources ols
```

```sh
biomcp get disease 'Fixture ambiguous disorder' gene-validity --source clingen \
  --classification Definitive --section-limit 2 --section-offset 1
```

```sh
biomcp get disease 'Fixture disease' gene-validity --source clingen \
  --classification limited --submitter 'Other Expert Panel'
```

```sh
biomcp get disease MONDO:0007254 --source ols --ontology mondo
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.disease-card/7`](/reference/schemas/biomcp-disease-card-7/), [`biomcp.disease-genes/10`](/reference/schemas/biomcp-disease-genes-10/), [`biomcp.disease-hierarchy/6`](/reference/schemas/biomcp-disease-hierarchy-6/), [`biomcp.disease-hpo-page/1`](/reference/schemas/biomcp-disease-hpo-page-1/), [`biomcp.disease-incidence/8`](/reference/schemas/biomcp-disease-incidence-8/), [`biomcp.disease-page/6`](/reference/schemas/biomcp-disease-page-6/), [`biomcp.disease-phenotypes/10`](/reference/schemas/biomcp-disease-phenotypes-10/), [`biomcp.disease-prevalence/2`](/reference/schemas/biomcp-disease-prevalence-2/), [`biomcp.disease-sites/7`](/reference/schemas/biomcp-disease-sites-7/), [`biomcp.disease-survival/8`](/reference/schemas/biomcp-disease-survival-8/), [`biomcp.disease-synonyms/6`](/reference/schemas/biomcp-disease-synonyms-6/), [`biomcp.disease-validity/1`](/reference/schemas/biomcp-disease-validity-1/), [`biomcp.disease-xrefs/6`](/reference/schemas/biomcp-disease-xrefs-6/), whose page lists its fields.

## Next

The [disease guide](/user-guide/disease/) shows every disease command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

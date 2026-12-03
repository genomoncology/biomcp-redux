---
title: biomcp get gene
description: "The BioMCP 1.0.0 command biomcp get gene: Reads one to twenty
  human genes, in the order you give, and optionally sections such as constraint
  or expression."
goal: Look up the arguments, sections and examples of biomcp get gene.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get gene
kind: reference
verified: 2026-12-03
---

`biomcp get gene` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads one to twenty human genes, in the order you give, and optionally sections such as constraint or expression. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Get gene identities and source annotations. Sources: civic, clingen, clinvar, gencc, gnomad, hgnc, hpa, mygene, oncokb, reactome, uniprot.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.

## Usage

```text
biomcp get gene [OPTIONS] <input...>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--constraint-release` | string | no |  | `v4.0`, `v4.1` | Choose a gnomAD release for MANE Select. Value form: string; example: --constraint-release v4.1. |
| `--section` | array | no |  | `protein`, `civic`, `clingen`, `gencc`, `clinvar`, `constraint`, `expression`, `pathways`, `oncokb`, `all` | Requested section words, preserving caller order and repetitions… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section clingen. |
| `--section-only` | boolean | no |  |  | Keep resolved identity and constraint rows. Use with the constraint section. Value form: boolean; example: --section-only. |
| `input` (position 1) | array | yes | min 1, max 20 |  | Gene symbols or IDs in order. Use spaces or commas. Form: get gene INPUT...; not --input. |

## Sections

Requested section words, preserving caller order and repetitions.
Trailing section words select sections. Use --section WORD to keep inputs that equal a section word as inputs.
A later word near a section name, or naming another record's section, is refused; give such an ID first or use --section.

| Section | Description |
| --- | --- |
| `protein` | Reviewed human proteins. |
| `civic` | CIViC gene curation. |
| `clingen` | ClinGen validity and dosage. |
| `gencc` | GenCC submitter assessments. |
| `clinvar` | ClinVar germline classification counts. |
| `constraint` | Population constraint metrics. |
| `expression` | Human Protein Atlas expression. |
| `pathways` | Human Reactome pathways. |
| `oncokb` | Keyed OncoKB annotations. |
| `all` | Every landed section. |

## Examples

The program's help gives these examples.

```sh
biomcp get gene KRAS
```

```sh
biomcp get gene BRAF
```

```sh
biomcp get gene SCN2A --section clingen
```

```sh
biomcp get gene FGF23 clingen --disable-sources clingen
```

```sh
biomcp get gene FGF23 clingen --fresh
```

```sh
biomcp get gene TP53 constraint --fields=loeuf
```

```sh
biomcp get gene TP53 constraint --constraint-release v4.1 --fields=loeuf
```

```sh
biomcp get gene TP53 BCR constraint --constraint-release v4.0 \
  --fields=loeuf,transcript --section-only
```

```sh
biomcp get gene TTK pathways --format md
```

## Reply

The reply is one JSON object. Its schema is [`biomcp.gene-cards/14`](/reference/schemas/biomcp-gene-cards-14/), whose page lists its fields.

## Next

The [gene guide](/user-guide/gene/) shows every gene command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

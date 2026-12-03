---
title: biomcp search adverse-event
description: "The BioMCP 1.0.0 command biomcp search adverse-event: Finds
  adverse event reports in FAERS, VAERS or MAUDE, five at a time."
goal: Look up the arguments, sections and examples of biomcp search adverse-event.
reader: A BioMCP user or agent checking one command
sidebar:
  label: search adverse-event
kind: reference
verified: 2026-12-03
---

`biomcp search adverse-event` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It finds adverse event reports in FAERS, VAERS or MAUDE, five at a time. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Search drug, device and vaccine adverse events. Sources: faers, maude, vaers.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp search adverse-event [OPTIONS] [text] [section]
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--aggregate` | string | no |  | `reactions`, `received-year`, `received-month` | Report counts. reactions: FAERS reaction-term buckets; needs MedDRA. received-year or received-month: FAERS or MAUDE reports per FDA receipt period between --received-from and --received-to, same names and filters as the search; partly covered periods are marked partial. Counts are reports, not rates or causes. Requires offset zero. Value form: string; example: --aggregate reactions. |
| `--drug` | array | no |  |  | FAERS drug names; OR. FAERS: repeat --drug to OR names. Each value takes one name. Other filters AND with the name group. FAERS_QUERY_MAX_BYTES caps the escaped query at 4096 bytes. Value form: repeatable values (repeat the flag); example: --drug "synthetic\\B". |
| `--drug-role` | string | no |  | `any`, `suspect` | FAERS drug role. Any (default) counts all roles, including concomitant. Suspect checks whole names on suspect entries. Narrow by receipt date. Report searches only for suspect. Value form: string; example: --drug-role suspect. |
| `--event-type` | string | no |  | `malfunction`, `injury`, `death`, `other` | MAUDE event type. MAUDE report event type on source event_type: malfunction, injury, death or other. Reports with an empty or "No answer provided" event type match no value and fall outside every event-type count. Value form: string; example: --event-type malfunction. |
| `--exact-term` | boolean | no |  |  | Search typed drug names only. FAERS searches other names by default. This keeps the typed names, as MAUDE and VAERS always do. Value form: boolean; example: --exact-term. |
| `--expand-drug-names` | boolean | no |  |  | FAERS no-op. FAERS: accepted for one release and changes nothing; FAERS widens drug names by default. Value form: boolean; example: --expand-drug-names. |
| `--limit` | integer | no | min 1, max 100 |  | Report headers, reaction terms or VAERS rows; default five. Value form: integer; example: --limit 1. |
| `--manufacturer` | string | no |  |  | MAUDE manufacturer. MAUDE manufacturer phrase on device.manufacturer_d_name. A report may list several devices; filters may match different devices. Value form: string; example: --manufacturer 'Synthetic maker'. |
| `--name-snapshot` | string | no |  |  | FAERS name snapshot. Keep the returned FAERS name resolution and filters. Value form: string; example: --name-snapshot &lt;name-snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--offset` | integer | no | min 0 |  | Report row offset; counts need zero. VAERS needs its snapshot. Value form: integer; example: --offset 0. |
| `--problem` | string | no |  |  | MAUDE product problem. MAUDE phrase on source product_problems. Value form: string; example: --problem 'Synthetic problem'. |
| `--product-code` | array | no |  |  | MAUDE product codes; OR. MAUDE exact source device.device_report_product_code; repeated codes join with OR. Value form: repeatable values (repeat the flag); example: --product-code ABC. |
| `--reaction` | string | no |  |  | FAERS MedDRA phrase. FAERS MedDRA term phrase match, not exact equality. Value form: string; example: --reaction 'synthetic reaction'. |
| `--received-from` | string | no |  |  | First date, YYYY-MM[-DD]. Inclusive FAERS or MAUDE FDA receipt lower bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year starts on its first day. Value form: string; example: --received-from 2024-01-01. |
| `--received-to` | string | no |  |  | Last date, YYYY-MM[-DD]. Inclusive FAERS or MAUDE FDA receipt upper bound, YYYY-MM-DD, YYYY-MM or YYYY; a month or year ends on its last day. Value form: string; example: --received-to 2024-12-31. |
| `--serious` | string | no |  | `any`, `death`, `hospitalization`, `lifethreatening`, `disabling`, `congenital-anomaly`, `other` | FAERS seriousness flag. FAERS report flag: any uses the source seriousness flag; the specific flags can overlap. Never a reaction outcome. Value form: string; example: --serious death. |
| `--snapshot` | string | no |  |  | VAERS snapshot. Retained VAERS table for source-free continuation. Value form: string; example: --snapshot &lt;snapshot&gt; (syntax; replace the placeholder with your retained value). |
| `--sort` | string | no |  | `reports` | VAERS order. reports sorts the whole table by decreasing event count, preserving source order for ties. Default: source order (alphabetical for symptoms). Value form: string; example: --sort reports; only with --source vaers. |
| `--source` | string | no |  | `faers`, `maude`, `vaers` | Source; default FAERS. VAERS requires an exact supported vaccine name. Value form: string; example: --source maude. |
| `text` (position 1) | string | no |  |  | Drug, device or vaccine. FAERS drug name, searched with the drug's other names unless --exact-term; MAUDE device phrase or exact supported VAERS vaccine, both searched as typed. Form: search adverse-event TEXT SECTION; not --text. |
| `section` (position 2) | string | no |  | `symptoms`, `seriousness`, `age` | VAERS table. Form: search adverse-event TEXT SECTION; not --section. |

## Sections

Independent VAERS table; omitted means reported symptoms.

| Section | Description |
| --- | --- |
| `symptoms` | Source reported symptom rows. |
| `seriousness` | Reports classified by source seriousness. |
| `age` | Source age groups. |

## Sources

`--source` picks the source to ask: [faers](/sources/faers/), [maude](/sources/maude/), [vaers](/sources/vaers/).

## Examples

The program's help gives these examples.

```sh
biomcp search adverse-event pembrolizumab
```

```sh
biomcp search adverse-event pembrolizumab --received-from 2024-01-01 \
  --received-to 2024-12-31
```

```sh
biomcp search adverse-event --source maude --manufacturer 'Synthetic maker' \
  --product-code ABC --product-code XYZ --problem 'Synthetic problem'
```

```sh
biomcp search adverse-event warfarin --exact-term --received-from 2025-01-15 \
  --received-to 2025-01-15 --limit 1
```

```sh
biomcp search adverse-event warfarin --drug-role suspect --exact-term \
  --received-from 2025-01-15 --received-to 2025-01-15 --limit 1
```

```sh
biomcp search adverse-event 'synthetic "A"' --drug 'synthetic\B' \
  --reaction 'synthetic reaction' --serious death --received-from 2024-01 \
  --received-to 2024-12 --limit 1
```

```sh
biomcp search adverse-event 'Synthetic medicine' --aggregate reactions \
  --limit 2
```

```sh
biomcp search adverse-event valsartan --source faers --limit 1 \
  --expand-drug-names
```

```sh
biomcp search adverse-event pembrolizumab --source faers --limit 1 --offset 0
```

```sh
biomcp search adverse-event 'infusion pump' --source maude \
  --event-type malfunction --received-from 2025-11-01 --received-to 2026-11-01 \
  --limit 1
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.adverse-event-page/7`](/reference/schemas/biomcp-adverse-event-page-7/), [`biomcp.vaers-summary/6`](/reference/schemas/biomcp-vaers-summary-6/), whose page lists its fields.

## Next

The [adverse-event guide](/user-guide/adverse-event/) shows every adverse-event command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

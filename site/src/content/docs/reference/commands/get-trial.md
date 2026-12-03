---
title: biomcp get trial
description: "The BioMCP 1.0.0 command biomcp get trial: Reads clinical trials
  by NCT ID, and optionally sections such as eligibility or locations."
goal: Look up the arguments, sections and examples of biomcp get trial.
reader: A BioMCP user or agent checking one command
sidebar:
  label: get trial
kind: reference
verified: 2026-12-03
---

`biomcp get trial` is a command of BioMCP 1.0.0, the command-line tool and MCP server that reads biomedical data sources. It reads clinical trials by NCT ID, and optionally sections such as eligibility or locations. A [section word](/concepts/progressive-disclosure/) after the identifier adds one more part of the record to the reply. This page lists its arguments, sections, examples and reply.

The program's help describes it:

> Get clinical trial details. Sources: ctgov, nci.
> Listed choices accept any letter case; replies use their listed spelling.
> Options apply to every listed source unless their description restricts them.
> Paging: --limit and --offset; --section-limit and --section-offset are the same options.

## Usage

```text
biomcp get trial [OPTIONS] <input...>
```

## Arguments

| Argument | Type | Required | Limits | Choices | Description |
| --- | --- | --- | --- | --- | --- |
| `--distance` | string | no |  |  | Positive radius in mi or km. Needs --lat and --lon. Value form: string; example: --distance 50km. |
| `--lat` | string | no |  |  | Latitude in degrees. With --lon, sort locations by straight-line miles and default to that section. Value form: string; example: --lat 39.96. |
| `--limit` | integer | no | min 1, max 200 |  | Up to 200 records per page. Sections other than locations also have byte limits. Value form: integer; example: --limit 1. |
| `--lon` | string | no |  |  | Longitude in degrees. Value form: string; example: --lon -83.00. |
| `--offset` | integer | no | min 0 |  | Skip characters in eligibility or NCI summary, records elsewhere. Value form: integer; example: --offset 0. |
| `--pool` | string | no |  |  | Stored record from a continuation. Value form: string; example: --pool &lt;pool&gt; (syntax; replace the placeholder with your retained value). |
| `--section` | array | no |  | `eligibility`, `outcomes`, `results`, `flow`, `baseline`, `arms`, `locations`, `contacts`, `references`, `documents`, `all`, `diseases`, `summary` | Optional intact source sections. Default cards only; diseases… (full rule with the sections). Value form: repeatable values (repeat the flag); example: --section outcomes. |
| `--source` | string | no |  | `ctgov`, `nci` | Defaults to ClinicalTrials.gov. No fallback. Value form: string; example: --source nci. |
| `--state` | string | no |  |  | Registry state label, ignoring ASCII case. Value form: string; example: --state ohio. |
| `--status` | string | no |  | `NOT_YET_RECRUITING`, `RECRUITING`, `ENROLLING_BY_INVITATION`, `ACTIVE_NOT_RECRUITING`, `SUSPENDED`, `TERMINATED`, `COMPLETED`, `WITHDRAWN`, `AVAILABLE` | Site status, such as RECRUITING. Value form: string; example: --status RECRUITING. |
| `input` (position 1) | array | yes | min 1, max 20 |  | 1–20 NCT IDs. Space or comma. Form: get trial INPUT...; not --input. |

## Sections

Optional intact source sections. Default cards only; diseases and summary require NCI. NCI locations, contacts, references and documents are unsupported.

| Section | Description |
| --- | --- |
| `eligibility` | Criteria and age/sex fields. |
| `outcomes` | Primary, secondary and other outcomes. |
| `results` | Posted outcomes and analyses, then flow, baseline and adverse events (ClinicalTrials.gov). |
| `flow` | Started, completed, and not completed by arm and period, with reasons (ClinicalTrials.gov). |
| `baseline` | Baseline populations, groups and measures (ClinicalTrials.gov). |
| `arms` | Arms and linked interventions. |
| `locations` | ClinicalTrials.gov sites with contacts. Count missing coordinates before radius filtering. |
| `contacts` | Central contacts and officials with roles. |
| `references` | Publication IDs and reference types. |
| `documents` | Document metadata and URLs. |
| `all` | All sections page separately. Flow and baseline stay in results. |
| `diseases` | NCI disease concepts and enrichment. |
| `summary` | NCI summary, paged by character. |

## Sources

`--source` picks the source to ask: [ctgov](/sources/clinicaltrials-gov/), [nci](/sources/nci/).

## Examples

The program's help gives these examples.

```sh
biomcp get trial NCT04303780
```

```sh
biomcp get trial NCT04303780 documents
```

```sh
biomcp get trial NCT05136196 --source nci
```

```sh
biomcp get trial NCT03734029 locations --limit 1
```

```sh
biomcp get trial NCT02563002 --section outcomes
```

```sh
biomcp get trial NCT04937062 eligibility --format md
```

```sh
biomcp get trial NCT06952504 --section arms \
  --fields=record,data.kind,data.label,data.intervention_names --limit 20
```

```sh
biomcp get trial NCT00627419 locations --lat 39.96 --lon -83.00 --limit 20
```

```sh
biomcp get trial NCT00627419 locations --state ohio --status RECRUITING \
  --lat 40 --lon -83 --distance 50km --limit 1 \
  --fields=facility,city,state,status,contacts,distance_mi
```

## Reply

The reply is one JSON object. Its schema is one of [`biomcp.nci-trial-cards/9`](/reference/schemas/biomcp-nci-trial-cards-9/), [`biomcp.trial-cards/11`](/reference/schemas/biomcp-trial-cards-11/), whose page lists its fields.

## Next

The [trial guide](/user-guide/trial/) shows every trial command at work. [Exit codes](/reference/error-codes/) gives what each exit code means, and [global options](/reference/global-options/) the options every command takes.

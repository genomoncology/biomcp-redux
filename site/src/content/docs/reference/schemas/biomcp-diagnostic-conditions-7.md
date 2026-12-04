---
title: Reply of biomcp get diagnostic (biomcp.diagnostic-conditions/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get diagnostic: the
  fields of schema biomcp.diagnostic-conditions/7."
goal: "Parse the biomcp.diagnostic-conditions/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-conditions/7
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) replies with `schema` set to `biomcp.diagnostic-conditions/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-conditions/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticConditions](#reply_diagnosticconditions). `query` holds [Reply_DiagnosticGet](/reference/schemas/types/#reply_diagnosticget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticConditions

[Native](/concepts/glossary/#native) GTR condition rows without ontology or clinical conversion.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete native IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_DiagnosticConditionRow](#reply_diagnosticconditionrow) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Exact owning test accession and version for every row. |

### Other types in this reply

2 more types appear only in this reply: [Reply_DiagnosticConditionReference](#reply_diagnosticconditionreference), [Reply_DiagnosticConditionRow](#reply_diagnosticconditionrow). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_DiagnosticConditionReference

A condition from the relation report or the exact version's list of labels.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Native MedGen identity, when the relation report supplies it. Optional. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Native source label. Optional. |

### Reply_DiagnosticConditionRow

Native condition relation from the reply's test.

| Field | Type | Meaning |
| --- | --- | --- |
| `condition` | [Reply_DiagnosticConditionReference](#reply_diagnosticconditionreference) | Source-given condition identity or label. |
| `mim_number` | string | Native MIM cell, including empty. |
| `snomed_ct_id` | string | Native SNOMED CT cell, including empty. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Native source test type. Optional. |

</details>

## Next

[`biomcp get diagnostic`](/reference/commands/get-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

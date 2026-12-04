---
title: Reply of biomcp search diagnostic (biomcp.diagnostic-page/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search diagnostic:
  the fields of schema biomcp.diagnostic-page/7."
goal: "Parse the biomcp.diagnostic-page/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-page/7
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search diagnostic`](/reference/commands/search-diagnostic/) replies with `schema` set to `biomcp.diagnostic-page/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-page/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticPage](#reply_diagnosticpage). `query` holds [Reply_DiagnosticSearch](/reference/schemas/types/#reply_diagnosticsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticPage

Source-ordered [native](/concepts/glossary/#native) diagnostic and medical-device submission candidates.

| Field | Type | Meaning |
| --- | --- | --- |
| `count_unit` | [Reply_DiagnosticCountUnit](/reference/schemas/types/#reply_diagnosticcountunit) or null | Exact meaning of the envelope total; supplied by the owning source command. Optional. |
| `distinct_id_total` | integer or null | Distinct complete native IDs across the selected relation collection. Optional. |
| `items` | list of [Reply_DiagnosticCandidate](#reply_diagnosticcandidate) | Complete source-owned rows in native order; envelope totals count native rows. Optional. |
| `product_code_counts` | [Reply_DiagnosticProductCodeCounts](#reply_diagnosticproductcodecounts) or null | 510(k) records by product code; present only when `--aggregate product-code` was asked. Optional. |
| `source_query` | string or null | Exact openFDA search expression sent for a PMA, 510(k) or device recall page; it names the field each filter matched. Optional. |

### Other types in this reply

8 more types appear only in this reply: [Reply_DiagnosticCandidate](#reply_diagnosticcandidate), [Reply_DiagnosticProductCodeCount](#reply_diagnosticproductcodecount), [Reply_DiagnosticProductCodeCounts](#reply_diagnosticproductcodecounts), [Reply_GtrConditionReference](#reply_gtrconditionreference), [Reply_GtrConditionRelation](#reply_gtrconditionrelation), [Reply_GtrGeneRelation](#reply_gtrgenerelation), [Reply_GtrNameMatch](#reply_gtrnamematch), [Reply_GtrTestRelation](#reply_gtrtestrelation). Open the list below to read their fields.

<details>
<summary>Fields of the 8 other types</summary>

### Reply_DiagnosticCandidate

A conflict is visible once without a selected name or card.

One of these forms:

- `identity_status` is `"pma-submission"`: Native PMA submission; supplements retain their own identity. Fields: `header` ([Reply_DiagnosticPmaHeader](/reference/schemas/types/#reply_diagnosticpmaheader)).
- `identity_status` is `"clearance"`: Native 510(k) record. Fields: `header` (object).
- `identity_status` is `"device-recall"`: One native product recall record; repeated event numbers remain separate records. Fields: `classification` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `header` ([Reply_DeviceRecallHeader](/reference/schemas/types/#reply_devicerecallheader)), `product_description` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `reason` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `identity_status` is `"who-ivd"`: One matched WHO product with cells from its first matching native row. Fields: `id` ([Reply_WhoProductId](/reference/schemas/types/#reply_whoproductid)), `manufacturer` (string), `marker` (string), `prequalification_year` (string), `product_name` (string).
- `identity_status` is `"resolved"`: One resolved native identity. Fields: `header` ([Reply_GtrHeader](/reference/schemas/types/#reply_gtrheader)), `matched` ([Reply_GtrTestRelation](#reply_gtrtestrelation) or null, optional), `name_match` ([Reply_GtrNameMatch](#reply_gtrnamematch) or null, optional).
- `identity_status` is `"missing-card"`: A native relation remains visible without a current card. Fields: `id` ([Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid)), `matched` ([Reply_GtrTestRelation](#reply_gtrtestrelation)).
- `identity_status` is `"conflict"`: Several incompatible native rows with the same exact accession/version. Fields: `id` ([Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid)), `name_match` ([Reply_GtrNameMatch](#reply_gtrnamematch) or null, optional), `problem` ([Reply_Problem](/reference/schemas/types/#reply_problem)).

### Reply_DiagnosticProductCodeCount

One FDA product code and the matching 510(k) records filed under it.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint64) | Matching 510(k) records with this product code. |
| `product_code` | [Reply_Text](/reference/schemas/types/#reply_text) | Native FDA product code. |

### Reply_DiagnosticProductCodeCounts

Matching 510(k) records counted by product code with openFDA's count facet (1019).

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_DiagnosticProductCodeCount](#reply_diagnosticproductcodecount) | Product codes in openFDA's order, most records first. |
| `limit_reached` | boolean | openFDA returned its most codes for one count, 1,000; more codes may exist. A narrower<br />decision-date range lists every code. |
| `sum` | integer (uint64) | Sum of the listed counts and the records without a product code. |
| `sum_matches_total` | boolean | The sum equals the page total, so every matching record is counted under a listed code. |
| `without_product_code` | integer (uint64) | Matching records openFDA counts under an empty product code; omitted when none. Optional. |

### Reply_GtrConditionReference

A checked native MedGen target with independently optional source label.

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | [Reply_Curie](/reference/schemas/types/#reply_curie) | Native MedGen identity from the condition relation. |
| `label` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Native source label. Optional. |

### Reply_GtrConditionRelation

Native condition membership; SNOMED cells never become GeneID.

| Field | Type | Meaning |
| --- | --- | --- |
| `condition` | [Reply_GtrConditionReference](#reply_gtrconditionreference) | Shared MedGen concept with source label. |
| `mim_number` | string | Native MIM cell, including empty. |
| `snomed_ct_id` | string | Native SNOMED CT cell, including empty; never a gene ID. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Complete owning test accession/version. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Native source test type. Optional. |

### Reply_GtrGeneRelation

Native gene relation; its numeric ID comes only from the gene row.

| Field | Type | Meaning |
| --- | --- | --- |
| `gene` | [Reply_GtrGeneReference](/reference/schemas/types/#reply_gtrgenereference) | Shared source-given GeneID and gene_symbol; absent GeneID stays absent. |
| `mim_number` | string | Native MIM cell, including empty. |
| `native_gene_or_snomed_ct_id` | string or null | Uninterpreted nonempty `gene_or_SNOMED_CT_ID` when it is not a checked NCBI Gene ID. Optional. |
| `native_medgen` | [Reply_Curie](/reference/schemas/types/#reply_curie) or null | Independent native MedGen identity from GTR_identifier. Optional. |
| `object_name` | string | Full source object_name without interpretation. |
| `test_id` | [Reply_GtrTestId](/reference/schemas/types/#reply_gtrtestid) | Complete owning test accession/version. |
| `test_type` | [Reply_GtrTestType](/reference/schemas/types/#reply_gtrtesttype) or null | Native source test type. Optional. |

### Reply_GtrNameMatch

How `--name` text sits in a GTR test name, ignoring letter case; hyphens and spaces in your text are optional; whole-word rows come first.

Values: `whole-word`, `partial-word`.

### Reply_GtrTestRelation

Source-owned native membership or one independent method-list entry.

One of these forms:

- `kind` is `"gene"`: Native gene relation row. Fields: `relation` ([Reply_GtrGeneRelation](#reply_gtrgenerelation)).
- `kind` is `"condition"`: Native condition relation row. Fields: `relation` ([Reply_GtrConditionRelation](#reply_gtrconditionrelation)).
- `kind` is `"method"`: One independent method-list entry. Fields: `relation` ([Reply_GtrMethod](/reference/schemas/types/#reply_gtrmethod)).

</details>

## Next

[`biomcp search diagnostic`](/reference/commands/search-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

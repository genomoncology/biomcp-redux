---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-drugs/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-drugs/6."
goal: "Parse the biomcp.adverse-event-drugs/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-drugs/6
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-drugs/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-drugs/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventDrugs](#reply_adverseeventdrugs). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventDrugs

A bounded report section; all rows belong to the exact header and snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `drugs` | [Reply_AdverseEventRecords_AdverseEventDrug](#reply_adverseeventrecords_adverseeventdrug) | One page of complete [native](/concepts/glossary/#native) rows. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact source report identity and version. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque retained source snapshot. Optional. |

### Other types in this reply

3 more types appear only in this reply: [Reply_AdverseEventDrug](#reply_adverseeventdrug), [Reply_AdverseEventIdentityCounts](#reply_adverseeventidentitycounts), [Reply_AdverseEventRecords_AdverseEventDrug](#reply_adverseeventrecords_adverseeventdrug). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_AdverseEventDrug

One absolute native drug row without its unbounded identifier arrays.

| Field | Type | Meaning |
| --- | --- | --- |
| `action_taken` | string or null | Native action_taken string; present empty values remain present. Optional. |
| `action_taken_label` | string or null | Published word for the action code, when the code is on openFDA's list. Optional. |
| `additional_information` | string or null | Native additional_information string; present empty values remain present. Optional. |
| `administration_route` | string or null | Native administration_route string; present empty values remain present. Optional. |
| `authorization_number` | string or null | Native authorization_number string; present empty values remain present. Optional. |
| `batch_number` | string or null | Native batch_number string; present empty values remain present. Optional. |
| `cumulative_dose` | string or null | Native cumulative_dose string; present empty values remain present. Optional. |
| `cumulative_dose_unit` | string or null | Native cumulative_dose_unit string; present empty values remain present. Optional. |
| `dosage_text` | string or null | Native dosage_text string; present empty values remain present. Optional. |
| `dose_form` | string or null | Native dose_form string; present empty values remain present. Optional. |
| `dose_interval_definition` | string or null | Native dose_interval_definition string; present empty values remain present. Optional. |
| `dose_interval_unit_number` | string or null | Native dose_interval_unit_number string; present empty values remain present. Optional. |
| `end_date` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source end date with original text when it cannot be checked. Optional. |
| `end_date_format` | string or null | Native end_date_format string; present empty values remain present. Optional. |
| `identity_counts` | [Reply_AdverseEventIdentityCounts](#reply_adverseeventidentitycounts) | Sizes only; original lists live behind named pages. |
| `index` | integer (uint32) | Absolute native array index. |
| `indication` | string or null | Native indication string; present empty values remain present. Optional. |
| `product_name` | string or null | Native product_name string; present empty values remain present. Optional. |
| `readministration_result` | string or null | Native readministration_result string; present empty values remain present. Optional. |
| `role` | string or null | Native role string; present empty values remain present. Optional. |
| `role_label` | string or null | Published word for the role code, when the code is on openFDA's list. Optional. |
| `separate_dose_count` | string or null | Native separate_dose_count string; present empty values remain present. Optional. |
| `start_date` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source start date with original text when it cannot be checked. Optional. |
| `start_date_format` | string or null | Native start_date_format string; present empty values remain present. Optional. |
| `structured_dose` | string or null | Native structured_dose string; present empty values remain present. Optional. |
| `structured_dose_unit` | string or null | Native structured_dose_unit string; present empty values remain present. Optional. |
| `treatment_duration` | string or null | Native treatment_duration string; present empty values remain present. Optional. |
| `treatment_duration_unit` | string or null | Native treatment_duration_unit string; present empty values remain present. Optional. |
| `unmapped_codes` | list of [Reply_AdverseEventUnmappedCode](/reference/schemas/types/#reply_adverseeventunmappedcode) | Coded fields whose present value is not on openFDA's published list; a field the source omitted is never listed. Optional. |

### Reply_AdverseEventIdentityCounts

Lengths of present native harmonized lists; missing stays absent.

| Field | Type | Meaning |
| --- | --- | --- |
| `application_number` | integer or null | Actual native application_number list length. Optional. |
| `package_ndc` | integer or null | Actual native package_ndc list length. Optional. |
| `product_ndc` | integer or null | Actual native product_ndc list length. Optional. |
| `rxcui` | integer or null | Actual native rxcui list length. Optional. |
| `spl_id` | integer or null | Actual native spl_id list length. Optional. |
| `spl_set_id` | integer or null | Actual native spl_set_id list length. Optional. |
| `unii` | integer or null | Actual native unii list length. Optional. |

### Reply_AdverseEventRecords_AdverseEventDrug

One complete-row page tied to the retained report snapshot.

| Field | Type | Meaning |
| --- | --- | --- |
| `offset` | integer (uint32) | Native section offset. |
| `records` | list of [Reply_AdverseEventDrug](#reply_adverseeventdrug) | Source ordered whole rows. Optional. |
| `total` | integer (uint64) | Complete selected section length, not report or patient count. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

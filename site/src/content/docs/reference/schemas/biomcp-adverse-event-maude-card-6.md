---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-maude-card/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-maude-card/6."
goal: "Parse the biomcp.adverse-event-maude-card/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-maude-card/6
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-maude-card/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-maude-card/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventMaudeCard](#reply_adverseeventmaudecard). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventMaudeCard

MAUDE card; [native](/concepts/glossary/#native) device/patient counts remain separate from array lengths.

| Field | Type | Meaning |
| --- | --- | --- |
| `available_sections` | list of [Reply_AdverseEventSection](/reference/schemas/types/#reply_adverseeventsection) | Named sections available in this report. Optional. |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `device_count` | integer (uint32) | Actual device-array length. |
| `event_date` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source event date with original text when it cannot be checked. Optional. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact selected report identity. |
| `narrative_count` | integer (uint32) | Actual narrative-array length. |
| `received` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source received date with original text when it cannot be checked. Optional. |
| `report_date` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source report date with original text when it cannot be checked. Optional. |
| `report_number` | string or null | Native report_number string; present empty values remain present. Optional. |
| `report_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact successful source request URL, never guessed. |
| `reported` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source reported date with original text when it cannot be checked. Optional. |
| `reported_device_count` | string or null | Native reported_device_count string; present empty values remain present. Optional. |
| `reported_patient_count` | string or null | Native reported_patient_count string; present empty values remain present. Optional. |
| `reported_to_fda` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source reported to fda date with original text when it cannot be checked. Optional. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque checked retained-report snapshot identity. Optional. |
| `source_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher overview, never a next step. |

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

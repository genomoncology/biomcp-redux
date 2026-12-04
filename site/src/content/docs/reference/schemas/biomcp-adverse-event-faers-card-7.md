---
title: Reply of biomcp get adverse-event (biomcp.adverse-event-faers-card/7)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get adverse-event:
  the fields of schema biomcp.adverse-event-faers-card/7."
goal: "Parse the biomcp.adverse-event-faers-card/7 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.adverse-event-faers-card/7
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get adverse-event`](/reference/commands/get-adverse-event/) replies with `schema` set to `biomcp.adverse-event-faers-card/7`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.adverse-event-faers-card/7` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_AdverseEventFaersCard](#reply_adverseeventfaerscard). `query` holds [Reply_AdverseEventGet](/reference/schemas/types/#reply_adverseeventget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_AdverseEventFaersCard

FAERS card with [native](/concepts/glossary/#native) report-level facts and independent collection lengths.

| Field | Type | Meaning |
| --- | --- | --- |
| `available_sections` | list of [Reply_AdverseEventSection](/reference/schemas/types/#reply_adverseeventsection) | Named sections available in this report. Optional. |
| `case_event_date` | string or null | Unchanged `patient.summary.narrativeincludeclinical`. openFDA fills it with the case event date only; its public FAERS data carries no case narrative. Optional. |
| `components` | list of [Reply_ComponentLabel](/reference/schemas/types/#reply_componentlabel) | Applicable component terms. Optional. |
| `drug_count` | integer (uint32) | Actual drug-array length, never count bucket. |
| `first_received` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Checked first receipt date, or unchanged source text. Optional. |
| `first_received_format` | string or null | Native first_received_format string; present empty values remain present. Optional. |
| `header` | [Reply_AdverseEventHeader](/reference/schemas/types/#reply_adverseeventheader) | Exact selected report identity. |
| `latest_received` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source latest received date with original text when it cannot be checked. Optional. |
| `latest_received_format` | string or null | Native latest_received_format string; present empty values remain present. Optional. |
| `patient` | [Reply_AdverseEventPatient](#reply_adverseeventpatient) or null | Fixed native patient strings. Optional. |
| `reaction_count` | integer (uint32) | Actual reaction-array length, never causal pairs. |
| `report_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Exact successful source request URL, never guessed. |
| `reporter` | [Reply_AdverseEventReporter](#reply_adverseeventreporter) or null | Optional reporter facts. Optional. |
| `seriousness` | [Reply_FaersSeriousness](#reply_faersseriousness) or null | Independent report flags with their native codes. Optional. |
| `snapshot` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Opaque checked retained-report snapshot identity. Optional. |
| `source_url` | [Reply_Text](/reference/schemas/types/#reply_text) | Publisher overview, never a next step. |
| `transmitted` | [Reply_ReportDate](/reference/schemas/types/#reply_reportdate) or null | Source transmitted date with original text when it cannot be checked. Optional. |
| `transmitted_format` | string or null | Native transmitted_format string; present empty values remain present. Optional. |
| `unmapped_codes` | list of [Reply_AdverseEventUnmappedCode](/reference/schemas/types/#reply_adverseeventunmappedcode) | Coded fields whose present value is not on openFDA's published list; a field the source omitted is never listed. Optional. |

### Other types in this reply

7 more types appear only in this reply: [Reply_AdverseEventPatient](#reply_adverseeventpatient), [Reply_AdverseEventReporter](#reply_adverseeventreporter), [Reply_FaersAgeUnit](#reply_faersageunit), [Reply_FaersSeriousness](#reply_faersseriousness), [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag), [Reply_FaersSeriousnessStatus](#reply_faersseriousnessstatus), [Reply_WithUnit_FiniteNumber_FaersAgeUnit](#reply_withunit_finitenumber_faersageunit). Open the list below to read their fields.

<details>
<summary>Fields of the 7 other types</summary>

### Reply_AdverseEventPatient

Native patient facts with the published word beside the sex code.

| Field | Type | Meaning |
| --- | --- | --- |
| `age` | [Reply_WithUnit_FiniteNumber_FaersAgeUnit](#reply_withunit_finitenumber_faersageunit) or null | Numeric age at onset with the reported unit code from FDA FAERS's `patientonsetage` and `patientonsetageunit`. Optional. |
| `age_unit_label` | string or null | Published word for the age unit code (800-805), when the code is on openFDA's list. Optional. |
| `sex` | string or null | Reported sex code as text, retaining empty strings from FDA FAERS's `patientsex`. Optional. |
| `sex_label` | string or null | Published word for the sex code, when the code is on openFDA's list. Optional. |
| `weight` | string or null | Patient weight in kilograms as text from FDA FAERS's `patientweight`. Optional. |

### Reply_AdverseEventReporter

Native reporter facts with the published word beside the qualification code.

| Field | Type | Meaning |
| --- | --- | --- |
| `country` | string or null | Reporter's country code as text, retaining empty strings from FDA FAERS's `reportercountry`. Optional. |
| `qualification` | string or null | Reporter qualification code as supplied, including an empty string. Optional. |
| `qualification_label` | string or null | Published word for the qualification code, when the code is on openFDA's list. Optional. |

### Reply_FaersAgeUnit

Units of age at onset from openFDA's `patientonsetageunit` code.

Values: `800`, `801`, `802`, `803`, `804`, `805`.

### Reply_FaersSeriousness

Independent overlapping report-level flags; no CTCAE or reaction-outcome conversion.

| Field | Type | Meaning |
| --- | --- | --- |
| `congenital_anomaly` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for a reported congenital anomaly from FDA FAERS's `seriousnesscongenitalanomali`. Optional. |
| `death` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for reported death from FDA FAERS's `seriousnessdeath`. Optional. |
| `disability` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for reported disability from FDA FAERS's `seriousnessdisabling`. Optional. |
| `hospitalization` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for reported hospitalization from FDA FAERS's `seriousnesshospitalization`. Optional. |
| `life_threatening` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for a reported life-threatening event from FDA FAERS's `seriousnesslifethreatening`. Optional. |
| `other` | [Reply_FaersSeriousnessFlag](#reply_faersseriousnessflag) or null | Flag for another reported serious outcome from FDA FAERS's `seriousnessother`. Optional. |

### Reply_FaersSeriousnessFlag

A FAERS seriousness flag with its original code and meaning.

| Field | Type | Meaning |
| --- | --- | --- |
| `code` | string | Original FAERS flag string, including an empty or unrecognized string. |
| `status` | [Reply_FaersSeriousnessStatus](#reply_faersseriousnessstatus) | Meaning assigned to the code, including an unrecognized status. |

### Reply_FaersSeriousnessStatus

Meaning of an individual FAERS seriousness flag.

| Value | Meaning |
| --- | --- |
| `recorded` | Code 1 records the outcome. |
| `not_recorded` | Code 2 leaves the outcome unrecorded. |
| `unrecognized` | Any other code, including an empty string. |

### Reply_WithUnit_FiniteNumber_FaersAgeUnit

A source number with its explicitly stated unit; missing units stay absent.

| Field | Type | Meaning |
| --- | --- | --- |
| `unit` | [Reply_FaersAgeUnit](#reply_faersageunit) or null | Publisher unit or code, without conversion or inference. Optional. |
| `value` | [Reply_FiniteNumber](/reference/schemas/types/#reply_finitenumber) | Unchanged numeric source value. |

</details>

## Next

[`biomcp get adverse-event`](/reference/commands/get-adverse-event/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

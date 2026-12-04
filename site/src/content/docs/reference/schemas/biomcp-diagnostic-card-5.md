---
title: Reply of biomcp get diagnostic (biomcp.diagnostic-card/5)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get diagnostic: the
  fields of schema biomcp.diagnostic-card/5."
goal: "Parse the biomcp.diagnostic-card/5 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.diagnostic-card/5
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get diagnostic`](/reference/commands/get-diagnostic/) replies with `schema` set to `biomcp.diagnostic-card/5`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.diagnostic-card/5` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_DiagnosticCard](#reply_diagnosticcard). `query` holds [Reply_DiagnosticGet](/reference/schemas/types/#reply_diagnosticget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DiagnosticCard

Exactly one source-owned diagnostic card; conflicts have no card variant.

One of these forms:

- `kind` is `"device-recall"`: Exact [native](/concepts/glossary/#native) medical device recall with an optional exact enforcement classification. Fields: `classification` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `classified` ([Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null, optional), `distribution_pattern` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `header` ([Reply_DeviceRecallHeader](/reference/schemas/types/#reply_devicerecallheader)), `initial_firm_notification` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `k_numbers` (list of [Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `pma_numbers` (list of [Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `product_description` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `product_quantity` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `reason` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `reported` ([Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null, optional), `root_cause` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `voluntary_mandated` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `kind` is `"gtr-test"`: Exact resolved GTR accession/version. Fields: `clia_number` (string), `header` ([Reply_GtrHeader](/reference/schemas/types/#reply_gtrheader)), `lab_test_id` (string), `laboratory_address` ([Reply_GtrLabAddress](#reply_gtrlabaddress) or null, optional), `laboratory_certifications` (list of [Reply_GtrLabCertification](#reply_gtrlabcertification), optional), `laboratory_directors` (list of [Reply_Text](/reference/schemas/types/#reply_text), optional), `last_touch_date` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `manufacturer_test_name` (string), `native_status` ([Reply_GtrNativeStatus](#reply_gtrnativestatus)), `order_url` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `sections` (list of [Reply_DiagnosticSection](/reference/schemas/types/#reply_diagnosticsection), optional), `state_license_numbers` (string), `state_licenses` (string), `test_create_date` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `test_deletion_date` (string), `test_development` (string), `test_order_code` (string), `test_url` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional), `xml_release_url` ([Reply_Text](/reference/schemas/types/#reply_text) or null, optional).
- `kind` is `"who-ivd-product"`: All native rows under one WHO Product ID. Fields: `id` ([Reply_WhoProductId](/reference/schemas/types/#reply_whoproductid)), `native_rows` (list of [Reply_WhoIvdRow](#reply_whoivdrow), optional).
- `kind` is `"pma-submission"`: Exact native FDA base or supplement, never an application-wide inferred claim. Fields: `header` ([Reply_DiagnosticPmaHeader](/reference/schemas/types/#reply_diagnosticpmaheader)), `sections` (list of [Reply_DiagnosticSection](/reference/schemas/types/#reply_diagnosticsection), optional).
- `kind` is `"clearance"`: Exact native 510(k) clearance, separate from PMA approval. Fields: `applicant` (string or null, optional), `date_received` (string or null, optional), `decision_code` (string or null, optional), `decision_date` (string or null, optional), `decision_description` (string or null, optional), `decision_reading` ([Reply_DecisionReading](/reference/schemas/types/#reply_decisionreading) or null, optional), `device_name` (string or null, optional), `k_number` ([Reply_DiagnosticDeviceId](/reference/schemas/types/#reply_diagnosticdeviceid)), `product_code` (string or null, optional).

### Other types in this reply

4 more types appear only in this reply: [Reply_GtrLabAddress](#reply_gtrlabaddress), [Reply_GtrLabCertification](#reply_gtrlabcertification), [Reply_GtrNativeStatus](#reply_gtrnativestatus), [Reply_WhoIvdRow](#reply_whoivdrow). Open the list below to read their fields.

<details>
<summary>Fields of the 4 other types</summary>

### Reply_GtrLabAddress

A laboratory's mailing address as published, without validation.

| Field | Type | Meaning |
| --- | --- | --- |
| `city` | [Reply_Text](/reference/schemas/types/#reply_text) or null | City. Optional. |
| `country` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Country. Optional. |
| `lines` | list of [Reply_Text](/reference/schemas/types/#reply_text) | Street lines in order. Optional. |
| `postcode` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Postal code. Optional. |
| `state` | [Reply_Text](/reference/schemas/types/#reply_text) or null | State or region. Optional. |

### Reply_GtrLabCertification

One laboratory certification as published; an expiration date is shown, never judged.

| Field | Type | Meaning |
| --- | --- | --- |
| `expiration_date` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Published expiration date. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) | Certification name, such as CLIA or CAP. |
| `number` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Certification number. Optional. |

### Reply_GtrNativeStatus

Native flags retain distinct source meanings and exact source codes.

| Field | Type | Meaning |
| --- | --- | --- |
| `lab_currStat` | string | Native laboratory current status. |
| `lab_pubStat` | string | Native laboratory public status. |
| `now_current` | string | Current version flag, not current clinical availability. |
| `test_currStat` | string | Native test current status. |
| `test_pubStat` | string | Native test public status. |

### Reply_WhoIvdRow

One original WHO CSV row; each repeated field retains its own row scope.

| Field | Type | Meaning |
| --- | --- | --- |
| `assay_format` | string | Complete native assay format cell; no interpretation or inferred date. |
| `manufacturer` | string | Complete native manufacturer cell; no interpretation or inferred date. |
| `marker` | string | Complete native marker cell; no interpretation or inferred date. |
| `prequalification_year` | string | Complete native prequalification year cell; no interpretation or inferred date. |
| `product_code` | string | Complete native product code cell; no interpretation or inferred date. |
| `product_name` | string | Complete native product name cell; no interpretation or inferred date. |
| `regulatory_version` | string | Complete native regulatory version cell; no interpretation or inferred date. |

</details>

## Next

[`biomcp get diagnostic`](/reference/commands/get-diagnostic/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

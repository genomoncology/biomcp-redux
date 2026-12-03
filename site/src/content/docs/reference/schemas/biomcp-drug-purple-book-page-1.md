---
title: Reply of biomcp search drug (biomcp.drug-purple-book-page/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-purple-book-page/1."
goal: "Parse the biomcp.drug-purple-book-page/1 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-purple-book-page/1
kind: reference
verified: 2026-12-03
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) and [`biomcp search`](/reference/commands/search/) reply with `schema` set to `biomcp.drug-purple-book-page/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-purple-book-page/1` prints the full JSON Schema.

## Fields

A field marked Optional can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugPurpleBookPage](#reply_drugpurplebookpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugPurpleBookPage

Paged presentations from one release, including the date on a zero-match search.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_PurpleBookPresentation](#reply_purplebookpresentation) | FDA rows in BLA and product number order. Optional. |
| `release_month` | string | FDA release month, not the download or import date. |
| `total` | integer (uint64) | Number of matching presentation rows. |

### Other types in this reply

One more type appear only in this reply: [Reply_PurpleBookPresentation](#reply_purplebookpresentation). Open the list below to read their fields.

<details>
<summary>Fields of the 1 other type</summary>

### Reply_PurpleBookPresentation

One product presentation in a dated FDA Purple Book release.

| Field | Type | Meaning |
| --- | --- | --- |
| `applicant` | string or null | Applicant on this FDA presentation row. Optional. |
| `approval_date` | string or null | FDA approval date as printed in the CSV. Optional. |
| `bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) | The application's BLA number. |
| `device` | string or null | FDA product presentation, such as a pre-filled syringe. Optional. |
| `first_interchangeable_exclusivity_expiration` | string or null | FDA first interchangeable exclusivity expiration date as printed, if published. Optional. |
| `interchangeability_date` | string or null | FDA interchangeability approval date as printed, if published. Optional. |
| `interchangeable` | boolean | Whether this row's FDA license type is Interchangeable. |
| `license_type` | [Reply_PurpleBookLicense](/reference/schemas/types/#reply_purplebooklicense) | FDA's own license type for this presentation. |
| `name` | string | The FDA proprietary name. |
| `product_number` | string | FDA product number, distinguishing presentations within a BLA. |
| `proper_name` | string | The FDA proper name. |
| `reference_bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) or null | BLA of the unique 351(a) row family with the reported reference name pair. Optional. |
| `reference_bla_candidates` | list of [Reply_DrugId](/reference/schemas/types/#reply_drugid) | BLA candidates when the FDA's reference names occur under multiple applications. Optional. |
| `reference_name` | string | The FDA reference product's proprietary name, empty when none is listed. |
| `reference_proper_name` | string | The FDA reference product's proper name, empty when none is listed. |
| `route` | string or null | FDA route of administration. Optional. |
| `strength` | string or null | FDA strength cell, including units. Optional. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

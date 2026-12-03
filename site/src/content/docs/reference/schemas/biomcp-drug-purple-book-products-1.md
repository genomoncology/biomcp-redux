---
title: Reply of biomcp search drug (biomcp.drug-purple-book-products/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-purple-book-products/1."
goal: "Parse the biomcp.drug-purple-book-products/1 reply: see what each field
  means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-purple-book-products/1
kind: reference
verified: 2026-12-03
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) and [`biomcp search`](/reference/commands/search/) reply with `schema` set to `biomcp.drug-purple-book-products/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-purple-book-products/1` prints the full JSON Schema.

## Fields

A field marked Optional can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugPurpleBookProducts](#reply_drugpurplebookproducts). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugPurpleBookProducts

One complete roster of matching applications from the active FDA release.

| Field | Type | Meaning |
| --- | --- | --- |
| `items` | list of [Reply_PurpleBookProduct](#reply_purplebookproduct) | Products in BLA order. Optional. |
| `references` | list of [Reply_PurpleBookReference](#reply_purplebookreference) | Reference names and application evidence shared by this roster. Optional. |
| `release_month` | string | FDA release month. |
| `total` | integer (uint64) | Number of matching applications. |

### Other types in this reply

3 more types appear only in this reply: [Reply_PurpleBookDesignationCount](#reply_purplebookdesignationcount), [Reply_PurpleBookProduct](#reply_purplebookproduct), [Reply_PurpleBookReference](#reply_purplebookreference). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_PurpleBookDesignationCount

How many matching presentations have this FDA designation.

| Field | Type | Meaning |
| --- | --- | --- |
| `count` | integer (uint32) | Presentations carrying this designation. |
| `license_type` | [Reply_PurpleBookLicense](/reference/schemas/types/#reply_purplebooklicense) | Published FDA designation. |

### Reply_PurpleBookProduct

One licensed application with counts and dates from its matching presentations.

| Field | Type | Meaning |
| --- | --- | --- |
| `applicant` | string or null | FDA applicant, when recorded in the active snapshot. Optional. |
| `approval_date_unreported` | integer or null | Presentations with no approval date, when other presentations supply one. Optional. |
| `approval_dates` | list of string | Distinct approval date cells when presentations differ or a cell cannot be ordered. Optional. |
| `bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) | FDA application number. |
| `designations` | list of [Reply_PurpleBookDesignationCount](#reply_purplebookdesignationcount) | Count of presentations under each FDA designation. |
| `earliest_approval_date` | string or null | Earliest recognized FDA approval date among the matching presentations. Optional. |
| `earliest_interchangeability_date` | string or null | Earliest recognized FDA interchangeability approval date among the matching presentations. Optional. |
| `first_interchangeable_exclusivity_expiration_unreported` | integer or null | Presentations without an expiration date, when other presentations supply one. Optional. |
| `first_interchangeable_exclusivity_expirations` | list of string | Distinct FDA first interchangeable exclusivity expiration dates, where published. Optional. |
| `interchangeability_date_unreported` | integer or null | Presentations with no interchangeability date, when other presentations supply one. Optional. |
| `interchangeability_dates` | list of string | Distinct interchangeability date cells when presentations differ or a cell cannot be ordered. Optional. |
| `name` | string | Proprietary name on the first matching FDA product number. |
| `other_applicants` | list of string | Other applicants FDA lists on matching presentations. Optional. |
| `other_names` | list of string | Other proprietary names FDA lists under this application. Optional. |
| `other_proper_names` | list of string | Other proper names FDA lists under this application. Optional. |
| `presentation_count` | integer (uint32) | Number of matching presentations. |
| `proper_name` | string | Proper name on the first matching FDA product number. |
| `references` | list of [Reply_PurpleBookReference](#reply_purplebookreference) | The references for this product when the roster matches several reference identities. Optional. |

### Reply_PurpleBookReference

One reference product named by FDA for the matching presentations.

| Field | Type | Meaning |
| --- | --- | --- |
| `bla` | [Reply_DrugId](/reference/schemas/types/#reply_drugid) or null | BLA when the FDA name pair identifies a single reference application. Optional. |
| `bla_candidates` | list of [Reply_DrugId](/reference/schemas/types/#reply_drugid) | Candidate BLAs when multiple applications share the published names. Optional. |
| `name` | string | FDA proprietary name of the reference product. |
| `proper_name` | string | FDA proper name of the reference product. |

</details>

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

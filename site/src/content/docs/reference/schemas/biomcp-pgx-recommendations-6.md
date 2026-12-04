---
title: Reply of biomcp get pgx (biomcp.pgx-recommendations/6)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get pgx: the fields
  of schema biomcp.pgx-recommendations/6."
goal: "Parse the biomcp.pgx-recommendations/6 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.pgx-recommendations/6
kind: reference
verified: 2026-12-04
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get pgx`](/reference/commands/get-pgx/) replies with `schema` set to `biomcp.pgx-recommendations/6`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.pgx-recommendations/6` prints the full JSON Schema.

## Fields

A field marked Optional, or optional in a list of forms, can be missing from a reply. Every other field is always there.

`result` holds [Reply_PgxRecommendations](#reply_pgxrecommendations). `query` holds [Reply_PgxGet](/reference/schemas/types/#reply_pgxget), a shared type. `query` repeats the request as BioMCP read it.

### Reply_PgxRecommendations

Independent recommendation contracts preserve [native](/concepts/glossary/#native) table and view shapes.

One of these forms:

- `representation` is `"view"`: Gene-keyed recommendation_view with native names and no inferred drug ID. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxRecommendation](#reply_pgxrecommendation), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)).
- `representation` is `"table"`: Exact drug selector uses the distinct native recommendation table. Fields: `header` ([Reply_PgxHeader](/reference/schemas/types/#reply_pgxheader)), `items` (list of [Reply_PgxDrugRecommendation](#reply_pgxdrugrecommendation), optional), `page` ([Reply_PgxPageInfo](/reference/schemas/types/#reply_pgxpageinfo)), `phenotypes` (list of [Reply_PgxPhenotypeRows](#reply_pgxphenotyperows), optional).

### Other types in this reply

3 more types appear only in this reply: [Reply_PgxDrugRecommendation](#reply_pgxdrugrecommendation), [Reply_PgxPhenotypeRows](#reply_pgxphenotyperows), [Reply_PgxRecommendation](#reply_pgxrecommendation). Open the list below to read their fields.

<details>
<summary>Fields of the 3 other types</summary>

### Reply_PgxDrugRecommendation

Source-native PgxDrugRecommendation fields; no clinical interpretation.

| Field | Type | Meaning |
| --- | --- | --- |
| `activityscore` | object or null | The source's own `activityscore` value, unchanged. Optional. |
| `allelestatus` | object or null | The source's own `allelestatus` value, unchanged. Optional. |
| `alternatedrugavailable` | boolean or null | The source's own `alternatedrugavailable` value, unchanged. Optional. |
| `classification` | string or null | The source's own `classification` value, unchanged. Optional. |
| `comments` | string or null | The source's own `comments` value, unchanged. Optional. |
| `dosinginformation` | boolean or null | The source's own `dosinginformation` value, unchanged. Optional. |
| `drugid` | [Reply_Curie](/reference/schemas/types/#reply_curie) | The source's own `drugid` value, unchanged. |
| `drugrecommendation` | string or null | The source's own `drugrecommendation` value, unchanged. Optional. |
| `guidelineid` | [Reply_Identifier_int64](/reference/schemas/types/#reply_identifier_int64) or null | The source's own `guidelineid` value, unchanged. Optional. |
| `id` | [Reply_Identifier_int64](/reference/schemas/types/#reply_identifier_int64) | The source's own `id` value, unchanged. |
| `implications` | object or null | The source's own `implications` value, unchanged. Optional. |
| `lookupkey` | object | The source's own `lookupkey` value, unchanged. |
| `otherprescribingguidance` | boolean or null | The source's own `otherprescribingguidance` value, unchanged. Optional. |
| `phenotypes` | object or null | The source's own `phenotypes` value, unchanged. Optional. |
| `population` | string or null | The source's own `population` value, unchanged. Optional. |
| `version` | integer or null | The source's own `version` value, unchanged. Optional. |

### Reply_PgxPhenotypeRows

One phenotype CPIC lists for the gene and drug, with its count of recommendation rows.

| Field | Type | Meaning |
| --- | --- | --- |
| `phenotype` | string | Native phenotype text for the gene; filter with --phenotype. |
| `rows` | integer (uint32) | Recommendation rows with this phenotype, across all pages. |

### Reply_PgxRecommendation

Source-native PgxRecommendation fields; no clinical interpretation.

| Field | Type | Meaning |
| --- | --- | --- |
| `activityscore` | object or null | The source's own `activityscore` value, unchanged. Optional. |
| `classification` | string or null | The source's own `classification` value, unchanged. Optional. |
| `comments` | string or null | The source's own `comments` value, unchanged. Optional. |
| `drugname` | string or null | The source's own `drugname` value, unchanged. Optional. |
| `drugrecommendation` | string or null | The source's own `drugrecommendation` value, unchanged. Optional. |
| `guidelinename` | string or null | The source's own `guidelinename` value, unchanged. Optional. |
| `guidelineurl` | string or null | The source's own `guidelineurl` value, unchanged. Optional. |
| `implications` | object or null | The source's own `implications` value, unchanged. Optional. |
| `lookupkey` | object | The source's own `lookupkey` value, unchanged. |
| `phenotypes` | object or null | The source's own `phenotypes` value, unchanged. Optional. |
| `population` | string or null | The source's own `population` value, unchanged. Optional. |
| `recommendationid` | [Reply_Identifier_int64](/reference/schemas/types/#reply_identifier_int64) | The source's own `recommendationid` value, unchanged. |

</details>

## Next

[`biomcp get pgx`](/reference/commands/get-pgx/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

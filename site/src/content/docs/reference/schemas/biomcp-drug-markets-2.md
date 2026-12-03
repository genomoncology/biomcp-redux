---
title: Reply of biomcp get drug (biomcp.drug-markets/2)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp get drug: the fields
  of schema biomcp.drug-markets/2."
goal: "Parse the biomcp.drug-markets/2 reply: see what each field means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-markets/2
kind: reference
verified: 2026-12-03
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp get drug`](/reference/commands/get-drug/) and [`biomcp get`](/reference/commands/get/) reply with `schema` set to `biomcp.drug-markets/2`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-markets/2` prints the full JSON Schema.

## Fields

A field marked Optional can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugMarkets](#reply_drugmarkets). `query` holds [Reply_DrugMarketsGet](#reply_drugmarketsget). `query` repeats the request as BioMCP read it.

### Reply_DrugMarkets

One row per market read, in the order drugsfda, ema, who-pq; `--source` reads one market.

| Field | Type | Meaning |
| --- | --- | --- |
| `markets` | list of [Reply_DrugMarket](#reply_drugmarket) | Each market's row from its own source; a market without a record says so. |

### Reply_DrugMarketsGet

A drug name's registration row in each market BioMCP reads: US FDA (Drugs@FDA), the EU centralised procedure (EMA) and WHO prequalification.

| Field | Type | Meaning |
| --- | --- | --- |
| `input` | [Reply_Text](/reference/schemas/types/#reply_text) | Complete brand or generic name, looked up in each market's source on its own. |
| `section` | list of [Reply_DrugSection](/reference/schemas/types/#reply_drugsection) | The markets section, alone. |
| `source` | [Reply_DrugSource](/reference/schemas/types/#reply_drugsource) or null | One market's source, to read only that market: drugsfda, ema or who-pq. Optional. |

### Other types in this reply

2 more types appear only in this reply: [Reply_DrugMarket](#reply_drugmarket), [Reply_DrugMarketState](#reply_drugmarketstate). Open the list below to read their fields.

<details>
<summary>Fields of the 2 other types</summary>

### Reply_DrugMarket

One market's record for the name, as its own source states it.

| Field | Type | Meaning |
| --- | --- | --- |
| `choice` | string or null | How this record was chosen among the matches. Optional. |
| `first_approval` | [Reply_AuthorizationDate](/reference/schemas/types/#reply_authorizationdate) or null | The record's first approval with the source's own date role: Drugs@FDA status date of the<br />earliest approved original submission, EMA marketing_authorisation_date, or WHO Date of<br />Prequalification. Dates are never compared or merged across markets. Optional. |
| `holder` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Drugs@FDA sponsor, EMA marketing authorisation holder, or WHO applicant. Optional. |
| `matches` | integer or null | How many records in this source matched the name; a found row is one of them. Optional. |
| `name` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The record's own name: Drugs@FDA brand shared by every product, EMA medicine name, or<br />WHO's INN, dosage form and strength cell. Optional. |
| `reason` | [Reply_Reason](/reference/schemas/types/#reply_reason) or null | Why a failed source gave no answer. Optional. |
| `record` | [Reply_Text](/reference/schemas/types/#reply_text) or null | Drugs@FDA application number, EMA product number or WHO reference number. Optional. |
| `source` | [Reply_DrugSource](/reference/schemas/types/#reply_drugsource) | The market's source: drugsfda (US FDA), ema (EU centralised procedure) or who-pq<br />(WHO prequalification). |
| `state` | [Reply_DrugMarketState](#reply_drugmarketstate) | Whether this source has a record for the name. |
| `status` | list of [Reply_Text](/reference/schemas/types/#reply_text) | The source's own status words: each distinct Drugs@FDA product marketing status, or the EMA<br />medicine status. WHO's list has no status column; every row on it is a prequalified product. Optional. |
| `url` | [Reply_Text](/reference/schemas/types/#reply_text) or null | The record's public page at the source. Optional. |

### Reply_DrugMarketState

Whether a market's source has a record for the name.

Values: `found`, `no-record`, `not-covered`, `failed`.

</details>

## Next

[`biomcp get drug`](/reference/commands/get-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

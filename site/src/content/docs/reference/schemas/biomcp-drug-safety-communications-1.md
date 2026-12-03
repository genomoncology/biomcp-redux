---
title: Reply of biomcp search drug (biomcp.drug-safety-communications/1)
description: "The JSON reply BioMCP 1.0.0 prints for biomcp search drug: the
  fields of schema biomcp.drug-safety-communications/1."
goal: "Parse the biomcp.drug-safety-communications/1 reply: see what each field
  means."
reader: A developer or agent parsing BioMCP JSON
sidebar:
  label: biomcp.drug-safety-communications/1
kind: reference
verified: 2026-12-03
---

BioMCP 1.0.0 prints one JSON object, the reply, for each command. [`biomcp search drug`](/reference/commands/search-drug/) and [`biomcp search`](/reference/commands/search/) reply with `schema` set to `biomcp.drug-safety-communications/1`. Read this page when your code parses that reply: it shows the fields this schema defines. [Shared types](/reference/schemas/types/) defines the rest.

`biomcp schema biomcp.drug-safety-communications/1` prints the full JSON Schema.

## Fields

A field marked Optional can be missing from a reply. Every other field is always there.

`result` holds [Reply_DrugSafetyCommunicationPage](#reply_drugsafetycommunicationpage). `query` holds [Reply_DrugSearch](/reference/schemas/types/#reply_drugsearch), a shared type. `query` repeats the request as BioMCP read it.

### Reply_DrugSafetyCommunicationPage

A bounded page of FDA Drug Safety Communications, newest first.

| Field | Type | Meaning |
| --- | --- | --- |
| `hint` | [Reply_Text](/reference/schemas/types/#reply_text) or null | What the list holds and where FDA's text comes from. Optional. |
| `items` | list of [Reply_DrugSafetyCommunication](/reference/schemas/types/#reply_drugsafetycommunication) | Matching communications, newest first. Optional. |
| `list_starts` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | The oldest date on FDA's index: FDA links an archived copy for earlier communications. Optional. |
| `searched` | integer or null | Communications whose page text was searched. Optional. |
| `seed_date` | [Reply_PartialDate](/reference/schemas/types/#reply_partialdate) or null | The date of the list BioMCP ships; rows FDA added later come from FDA's index. Optional. |
| `text_searched` | integer or null | Communications whose page text was available to search. Optional. |
| `total` | integer (uint64) | Matching communications. |

## Next

[`biomcp search drug`](/reference/commands/search-drug/) gives the command's arguments; [reply schemas](/reference/schemas/) lists every reply.

---
title: Glossary
description: Definitions of BioMCP source and reply terms.
goal: Look up the terms used to describe sources, records and paging.
reader: A BioMCP reader checking terminology
kind: reference
verified: 2026-12-03
---

## Registry

A **registry** is an organized list of records. A trial registry lists registered studies. BioMCP's own source registry lists the sources it can read and their settings and terms. See [data sources](/sources/).

## Category

A source **category**, also called a use group, describes how BioMCP classifies the publisher's terms. Individual records or fields can carry their own terms. See [use groups](/sources/#use-groups).

## Continuation

A **continuation** is the information that lets BioMCP pick up a search or read where it stopped. Use the page command from `next` to carry the original filters and position forward.

## Identity card

An **identity card** is the main `get` reply for a record. It identifies the record by its source's ID and gives its basic details. Ask for a section, such as a drug's label, to read more.

## Bundle

A **bundle** is a local copy of a publisher's dataset, such as GTR or HGNC, that BioMCP downloads with `biomcp sync` and reads from the store. A small bundle downloads the first time a command needs it; a large one, such as GTR, waits for you to run `biomcp sync`. See [local data](/local-data/).

## Store

The **store** is the folder where BioMCP keeps what it has downloaded: cached replies, bundles, pools and snapshots. `biomcp store clean` removes expired entries and keeps bundles. See [local data](/local-data/).

## Pool

A **pool** is a search result that BioMCP keeps in the store so that the next page of the same search reads the same rows. Page commands carry its ID as `--pool`. A pool expires; a page command that names an expired pool exits with code 3, and the search must start again. See [troubleshooting](/troubleshooting/#exit-code-3-the-pool-expired).

## Native

**Native** means as the source publishes it: the source's own field names, values, codes, order and totals, before BioMCP adds anything. A native total is the count the source reports, not a count BioMCP made.

# 1721 — A plain drug name learns of a Major interaction filed under one route

Status: WITHDRAWN.

Reason: Taken into 1720: the same files, data and proof

Milestone: 1.1.

## Problem

Since ticket 1719 a pair of drugs names another FORM of the same drug if DDInter lists a stronger interaction for it: insulin isophane, liposomal bupivacaine. ROUTES were left out: "(topical)", "(ophthalmic)", "(nasal)", "(otic)". Counted on December 30, 2026 over the installed data: 1,841 pairs in which a route's record lists a higher level than the drug's plain record, or lists the pair where the plain one doesn't; the highest level is Major in 50, Moderate in 1,544 and Minor in 247. Nobody who asks for the plain name learns of them.

## Outcome

Somebody who asks for a drug by its plain name learns of a Major interaction that DDInter lists only for one route of it.

## Rules

- Read the 50 first, by eye, and write down which of them a clinician would want to see. If they are noise from DDInter's filing, close this ticket with that table.
- If they matter: the same rule and the same place as 1719, for Major only. Moderate and Minor aren't named; the reply doesn't become partial for them.

## Proof

The 50 pairs both ways; 2,000 other pairs byte for byte as before.

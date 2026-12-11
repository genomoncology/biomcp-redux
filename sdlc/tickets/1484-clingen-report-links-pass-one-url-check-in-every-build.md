# 1484 — ClinGen report links pass one URL check in every build

Status: OPEN.

## Outcome

ClinGen report links pass through one URL check whether or not the fetch layer is built, so the conversion and the live adapter can never accept different links.

## Why

The reviewer of 1452 found that without the fetch layer, ClinGen's report links go through a hand-written second copy of the URL check, which can drift from the main check.

## Starts from

The ClinGen conversion added in 1452 and the URL check it copies. Move the check to a crate both builds share (as 1452 did for the table reader in biomcp-decode), and delete the copy.

## Keeps

The accepted and refused link forms stay exactly as the main check has them.

## Proof

One check function used by both builds; the existing ClinGen conversion and adapter tests pass; a test that the conversion refuses a link the main check refuses.

# 1488 — Safety communication conversions refuse what the live read refuses

Status: OPEN.

## Outcome

The FDA safety communications conversion refuses exactly what BioMCP's live read refuses: an index link outside `/drugs/` and a page with no visible text.

## Why

1487's review found two inputs the live read refuses, but only while fetching, that the conversion `fda_dsc::to_communication` still returns as a record. A conversion must produce what the live read produces for the same input.

## Starts from

The live fetch path's link and page checks in the safety communications adapter. Move them into the mapping both paths share, so they run once.

## Keeps

Reply JSON, and everything else the live read and the conversion accept today.

## Proof

Two synthetic conversion tests, one per input, refused on the branch and returned on main. The safety communication cases pass, and so do the fast check and the docs check.

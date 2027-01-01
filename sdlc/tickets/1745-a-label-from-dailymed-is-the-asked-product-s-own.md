# 1745 — A label from DailyMed is the asked product's own

Status: OPEN.

Milestone: 1.1
Reader: yes, because another product's label could be given as the asked one's.

Worth: A, wrong labels on main since 1714; in no release.
Files: `crates/biomcp-query/src/drug/dailymed_history.rs`, `dailymed_history/find.rs`, `drug/cber.rs`, cases. After 1736, which changes the same files.

## Outcome

A product's label history from DailyMed is that product's, or the reply offers the labels to choose from. It never says that DailyMed lists none while DailyMed lists some.

## Problem

A fresh reader asked for about 290 biologics on December 31, 2026 and got 30 wrong answers. 1.0.4 gives no DailyMed labels here and says so.

| Asked | Answers | Right |
|---|---|---|
| Zostavax | M-M-R II's label, headed "Zostavax" | none: M-M-R II's label carries Zostavax's licence number for the diluent in its box |
| Fluvirin | the H1N1 vaccine of 2009 | none under that name |
| Prolastin, Prolastin-C | Glassia | Prolastin-C's own two labels |
| Kogenate FS, Helixate FS; Monoclate-P | Advate; Hemofil M | not these |
| onasemnogene abeparvovec, antihemophilic factor, fibrinogen, thrombin, hepatitis B vaccine | one brand's label, opened | several brands to choose from |
| Fluzone High-Dose, HyperRAB, Botulism Antitoxin, voretigene, and vaccines or factors by generic name | "DailyMed lists no matching label set" | it lists some |
| HPC, Cord Blood; hepatitis B immune globulin | some of the labels | all: Clinimmune and MD Anderson, HepaGam B |
| Elevidys, `--find "acute liver failure"` | "present from DailyMed's earliest version" | it starts at version 4; versions 4 and 10 have no boxed warning |
| Hemofil M | leaves out the version of March 23, 2009 | two versions are numbered 1 |
| Plasma-Lyte | "Drugs@FDA does not hold this product" | it holds six |

## Change

- A label found by any way, licence number or name, opens only when DailyMed's own list of the products in that label holds the asked name. Otherwise it isn't given as the asked product's.
- A generic name opens a label only when DailyMed lists one product under it. With several, all are offered. The names of a biologic come from the Purple Book: its proper name and its brands.
- "None" is said only when DailyMed answered to every one of those names with nothing.
- A version is known by its number and its day. "Present from the earliest version" is said only after every version was read.
- No list of names or products is kept.

## Proof

- A whole source: every product of FDA's Purple Book under CBER, by brand and by proper name, starting from FDA's rows. The label opened names the product asked, and each "none" is checked at DailyMed. Counts in the handover.
- The rows above, recorded, a few as cases: red before the change.
- The seven CAR-Ts, and 30 products whose history comes from Drugs@FDA, answer as before.

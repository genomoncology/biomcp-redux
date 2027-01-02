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

## Where this stands

Round 2 (88dd964c72) was rejected on January 1, 2027: where the Purple Book has the typed words in a proper name, only those licences counted, so ragweed opened the tablet Ragwitek and left out the injectable extracts, peanut said none, and hepatitis A vaccine left out Vaqta.

Round 3, the rule as decided after one stop (the commit before this one records why):

1. A set belongs to a typed name by a licence of FDA's Purple Book under CBER, when the name is a brand of the licence or the licence's proper name holds all its words, and DailyMed lists in the set a product by a name FDA gives that licence (one request with the number and the name). DailyMed answers to a licence number with every set that prints it, as M-M-R II's set prints Zostavax's for its diluent, so the number alone never counts. One brand of a licence with several is confirmed by that brand alone.
2. A set also belongs when DailyMed lists a product in it by the typed name. Neither way shuts the other out.
3. A label opens only for a whole name: a brand with one confirmed set under its own licence (the reply names the other sets and offers them as next steps), a whole proper name to which one set belongs, or, for a name the Purple Book lacks, the whole name of a product in the one set. Everything else is offered by title.
4. When nothing belongs, the licence's sets without the name, or else the sets that DailyMed's plain search finds by the name and the licence's names, are offered, `partial`, with the sentence that each can be another product's. "None" needs all of these empty.
5. More sets than the one page read (100), or more than 40 licences: the reply gives the first page after the licences' sets, says the total that DailyMed reports, and is `partial`.

Measured in a script over 877 names (the 683 names of CBER's products and 194 everyday names and words) against the program of round 2, before any code:

| | Names |
|---|---|
| Opens, offers, offers with the warning, none | 383, 294, 119, 81 |
| The five rejected rows | each gets the sets it lacked |
| Brands that open in round 2 and stop opening | none; ActHIB, Gammagard, Recombinate, BAT, Gammaked and Prolastin-C Liquid open their own set and name 1 to 5 others |
| Names that find a set in round 2 and get none | none |
| Zostavax, Zoster Vaccine Live, Fluvirin | offered with the warning, not opened |
| Names that newly open where round 2 says DailyMed lists no such product | none |
| Names, not brands, that go from opened to offered in `label-history` | 33: 11 whole proper names that another licence's proper name also holds, such as Varicella Virus Vaccine Live (Varivax and ProQuad), and 22 parts of names, such as factor X and voretigene |
| Too wide | 14, such as milk (253 sets) and vaccine (97 licences) |

The code is written and NOT YET BUILT: both build machines were full. `label_sets.rs` holds the rule in one function for `label` and `label-history`; `purple_book::label_names` says what a typed name is among the licences. The case `label-sets-of-a-name` is red against round 2 (peanut absent, hepatitis A vaccine 4 sets of 7, typhoid vaccine 3 of 6, milk failed); its replies are not recorded yet.

Left to do: build, record the cases, run the built program over the 877 names, the gates.

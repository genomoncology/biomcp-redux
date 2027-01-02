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

The built program, asked for 877 names on January 2, 2027 (the 683 names of CBER's products and 194 everyday names and words), against the program of round 2:

| | `label-history` | `label` |
|---|---|---|
| Opens | 400 | 452 |
| Offers, `complete` | 264 | 227 |
| Offers with a warning or the first of more, `partial` | 129 | 130 |
| None | 82 | 67 |
| Failed, as in round 2 | 2: milk, Protein S | 1: dog |
| Brands that opened and stop, or open another set | none of 213 | none of 249 |
| Names that found a set and get none | none | none |
| Names, not brands, that go from opened to offered | 33 | 41 |
| Newly opened, each under its own licence | 4 | 4 |

- The five rejected rows have their sets: ragweed 30, timothy grass 9, peanut 12, hepatitis A vaccine 7, typhoid vaccine 6. Zostavax and Fluvirin open nothing and offer the other product's set with the warning.
- The program and the rule as measured in a script differ for 12 names. For 8, DailyMed has withdrawn sets since (Obizur's only one, two of Fluzone's six). Cat offers 19 sets of 161 where the script counted 22. Alpha-1 antitrypsin opens Aralast, as before, through ChEMBL's name. Milk and Protein S fail.
- The run found one fault, now mended: a brand printed beside others, such as Kogenate, said "none" without a search by the licence's proper name. 17 such names now offer what that search finds, with the warning.

Not solved, and the same in round 2: for milk and Protein S, Drugs@FDA's search finds more than the 250 records read, so the history fails before DailyMed is asked. For dog, `label` fails because DailyMed finds more sets than one page. None of the three says "none". `candida label` now opens one of the two products that openFDA lists as Candida, `partial`, with the other as a next step; round 2 opened the skin test Candin.

`label_sets.rs` holds the rule in one function for `label` and `label-history`; `purple_book::label_names` says what a typed name is among the licences. Since round 2 the product code gained 732 lines and lost 433, so it did not get shorter.

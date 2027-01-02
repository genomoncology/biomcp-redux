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

Round 2 is built on the ticket branch (88dd964c72) and was rejected on January 1, 2027. Where the Purple Book has the typed words in a proper name, only those licences counted: ragweed opened the tablet Ragwitek and left out the injectable extracts, peanut said none, hepatitis A vaccine left out Vaqta. What that build measured and changed is in the commits before this one.

Round 3 is measured and not built. Its rule: a set belongs to the typed name by (a) a licence whose proper name holds all the typed words, (b) the licence of which the name is a brand, or (c) a product that DailyMed lists in the set by that name. One set of a whole name opens; everything else is offered. A script put it through 877 names (the 683 names of CBER's products and 194 everyday names and words) and compared each answer with the built program's.

| | Names |
|---|---|
| Opens, offers, none by (a), (b) and (c) | 408, 341, 128 |
| The five rejected rows | each gets the sets it lacked |
| Brands of the 75 without a set in round 3's first table | none left |
| Brands that open today and would only be offered | 6: Gammagard, Prolastin-C Liquid, Recombinate, ActHIB, Gammaked, BAT |
| Names that would newly open a set, by the licence number alone | 51; for 38 of them today's reply says that DailyMed lists no product by that name in the set, among them Zostavax and Zoster Vaccine Live (M-M-R II's label) and Fluvirin (the H1N1 vaccine of 2009) |
| Other names that DailyMed's choice opens today and that would be offered | 34 in `label-history`: 11 whole proper names that another licence's proper name also holds, such as Varicella Virus Vaccine Live (Varivax and ProQuad), and 23 others, mostly parts of names such as factor X and voretigene |
| Names that are offered today and get no set by (a), (b) or (c) | 25: 21 old brands and one proper name whose licence has no set, which today get the sets found by the licence's proper name, and three everyday names |
| Sets that belong by (c) though their title has none of the typed words | 306 under 29 names, kits and mixes that hold a product by that name; one of them would open: Normal Horse Serum opens the black widow antivenin kit |
| Names of more than 100 sets or 40 licences | 11: aspirin 663, water 622, metformin 538, lisinopril 372, milk 235, saline 197, human 128, Tylenol 125, vaccine 117, venom 112, bee venom 108 |

Stopped before any code, on two findings.

1. The licence number alone doesn't say whose label a set is. DailyMed answers to a number with every set that prints it, and M-M-R II's set prints Zostavax's number for the diluent in its box. The built program therefore also asks DailyMed whether a product in the set is listed by a name of that licence, in one request with the number and the name. That is how Tdvax opens today (by the licence's proper name) while Zostavax is offered with the warning. (a) and (b) as written drop the second half, and the first two rows of this ticket come back.
2. Six brands stop opening: for ActHIB, Gammagard, Recombinate and BAT, (c) adds sets of other licences (Pentacel holds a product named ActHIB); for Gammaked and Prolastin-C Liquid, (b) adds the other brand's sets of the same licence.

Question for the project manager. May (a) and (b) keep the confirmation by name, with unconfirmed sets offered and warned of as today? And when a brand's own licence has one confirmed set while (c) finds sets of other licences: open it and name the others in the reply (recommended; the number and the name together are the join of two curated sources), or offer them all and accept that these six stop opening?

Not measured: the recommended form over all names. Today's program is that form for a brand, so every brand that opens today keeps opening; for parts of proper names it needs one more request per licence.

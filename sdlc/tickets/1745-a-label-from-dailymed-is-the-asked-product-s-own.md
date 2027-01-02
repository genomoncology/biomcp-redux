# 1745 — A label from DailyMed is the asked product's own

Status: OPEN.

Milestone: 1.1
Reader: yes, because another product's label could be given as the asked one's.

Worth: A, wrong labels on main since 1714; in no release.
Files: `crates/biomcp-query/src/drug/label_sets.rs`, `dailymed_history.rs`, `openfda_label/recovery.rs`, `aliases/named_get.rs`, `purple_book/licence.rs`, cases.

## Outcome

Asked for a product's label or its history, a user gets that product's from DailyMed, or the labels to choose from and how each group was found. A reply never says "none" while DailyMed has some, and never opens another product's label. On main, Zostavax opens M-M-R II's label and Plasbumin that of Optison, an ultrasound agent.

## The rule

It is asked where Drugs@FDA or openFDA doesn't hold the typed name itself. If DailyMed only matched the name, as it finds a hand gel for adrenaline, a name that another source gives goes first.

1. DailyMed is asked for the typed name, and without its punctuation when that finds nothing. All that it returns is kept.
2. The sets stand in this order: those whose document names the product exactly so; the rest of what DailyMed found; and the sets of the name's Purple Book licences that DailyMed's search leaves out, with a warning.
3. A label opens when one document names the product exactly so. For a brand of the Purple Book it also opens when one document alone is under the brand's own licence number and goes by a name FDA gives that licence. A generic name opens none.
4. An opened brand names the other sets of its licence, with the call that lists them.
5. `complete` needs every set that DailyMed and the licences count. 20 documents are read for one name; beyond that the sets are not sorted and the reply is `partial`. "None" needs all of it empty and no licensed product known by the name.

No list of names or products is kept. Two versions with one number are both listed, and "present from the earliest version" needs every version read.

## Proof

The built program was asked for 1,070 names on January 2, 2027: every brand and proper name of FDA's biologics, and brands and plain words beside them. Counted are those for which Drugs@FDA or openFDA doesn't hold the typed name itself.

| | `label-history`, 993 names | | `label`, 561 names | |
|---|---|---|---|---|
| | main | now | main | now |
| opens a label | 471 | 265 | 126 | 84 |
| offers labels | 201 | 576 | 129 | 354 |
| none | 292 | 151 | 293 | 122 |
| could not be read | 29 | 1 | 13 | 1 |

142 and 171 names go from none to a list. Every difference from the rule as it was measured beforehand has a cause: a name that finds over 100 sets, or another source's name that Drugs@FDA holds.

Cases: `label-history-own-product.yaml`, `label-sets-of-a-name.yaml`.

## What stays wrong

- Evithrom and Histatrol, whose documents don't use the brand, are one offer with a warning. The label is the right one.
- Where openFDA itself holds a label under a shared proper name, `label` still opens one of several, as Prothrombin Complex Concentrate (Human) opens Balfaxar.
- A generic name's own products don't always stand first: Priorix is third of three for Measles, Mumps and Rubella Vaccine Live. Putting the licence's sets first would head "Influenza virus vaccine" with the H1N1 vaccine of 2009.
- Saline, Ringer's and Cortizone-10 still open an application of sodium chloride or hydrocortisone in Drugs@FDA, by another source's name, as on main.
- Alpha-1 antitrypsin and typhoid vaccine find no set by that name; the reply is `partial` and says what was asked. FDA's substance code would join the first to its six labels.

## Where this stands

Built and measured. Left: record the replies that five older label cases and three older history cases now ask for, then the gates.

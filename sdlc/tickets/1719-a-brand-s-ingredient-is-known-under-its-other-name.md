# 1719 — A brand's ingredient is known under its other name

Status: OPEN.

Milestone: 1.0.4.
Worth: A, because the reply sets a Major interaction aside that it shows.

## Problem

Found in the last review of 1.0.4, each asked again on December 29, 2026. A brand's ingredients are compared with a source's record by spelling, so the same drug under another name counts as missing.

1. `get drug propranolol interactions --partner Combivent` shows the Major row with Salbutamol and says "No matching ingredient record is shown". Salbutamol is albuterol. The offered call, `--partner "albuterol sulfate"`, finds nothing. DuoNeb the same; Activella and Femhrt with Norethisterone, which is norethindrone. 1.0.3 shows the same rows without the false sentence.
2. `get drug Ecotrin interactions` (Bayer, Alka-Seltzer): `absent`, "Searched for aspirin". DDInter holds aspirin as Acetylsalicylic acid, 654 interactions, and `get drug aspirin interactions` finds it. Fiasp and Novolog the same with insulin aspart.
3. `get drug Prempro interactions` (Duavee) offers `get drug "estrogens, conjugated" interactions`. The name is split at its comma, and the call opens Estradiol. DDInter holds Conjugated estrogens.
4. `search drug Lonsurf --source civic` shows therapy 834, Trifluridine And Tipiracil Hydrochloride, and says that no matching record is shown.
5. `get drug Combipatch interactions` is `complete` with Norethisterone's 303 rows. The product holds estradiol too.

## Outcome

A brand's reply knows its ingredient under every name that BioMCP itself can resolve, and never says that a record is missing which it shows.

## Rules

- An ingredient is covered when the record shown is the one that this source opens for the ingredient's name, however either is spelled, salts included.
- If a record is shown and BioMCP can't tell which ingredient it covers, the reply says exactly that, with the record's name. "No matching ingredient record is shown" stands only where no record is shown.
- An offered call opens the ingredient it names. A name that holds a comma is offered in a form that isn't split.
- `complete` never stands for a brand while an ingredient known to BioMCP wasn't searched.
- What is right today stays: no plain drug turns partial, no row is lost, no further question to FDA for a plain name.

## Proof

- The calls above, both ways round where there is a partner.
- About 140 brands of several ingredients and 93 common names, before and after, side by side: no false sentence, no row lost, no plain name changed; every offered call run, and it opens the ingredient it names or says honestly that the source has none.
- The 60 names compared.

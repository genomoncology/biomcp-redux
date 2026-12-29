# 1708 — A brand of two drugs never shows one drug's interactions as all

Status: OPEN.

Milestone: 1.0.4

## Outcome

Somebody who asks for the interactions of a brand made of two drugs never takes one drug's list for the whole.

## Why

With 1.0.3, asked on December 28, 2026 at DDInter:

| Asked | Answer | What is missing |
| --- | --- | --- |
| Entresto (sacubitril and valsartan) | `complete`, 15 interactions, all of sacubitril | valsartan has 583 |
| Lotrel (amlodipine and benazepril) | `complete`, 426, all of benazepril | amlodipine has 715 |
| Symbicort (budesonide and formoterol) | `complete`, 596, all of budesonide | formoterol has 460 |

A notice names the drug that was asked, but not that the brand holds a second one. 1697 already answers other brands of several drugs, such as Adderall, as `partial`.

## Cause

`with_aliases` in crates/biomcp-query/src/drug/alias_lookup.rs tries each name that a source's record states. For these three a record states one ingredient's name outright and is taken as the drug. The check for several drugs that 1697 added runs only on the way over a salt.

## Change

- The check for several drugs comes first, for every name, at the sources that file by ingredient: DDInter, WHO's two lists, CIViC.
- Such a brand is `partial`. The reply names all its ingredients, says whose interactions it shows, and gives the finished call for each ingredient that it doesn't show.
- No merged list: DDInter's records are about single drugs.

## Not in this ticket

Finding products by their typed ingredients: 1700.

## Proof

- Entresto, Lotrel and Symbicort as cases, red before.
- Twenty brands of two or more drugs and twenty of one, the most prescribed: none of the first is `complete` with one ingredient, all of the second as before.

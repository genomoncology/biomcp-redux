# Searches that find nothing under an everyday spelling

Recorded on 2027-01-01 by `biomcp --record` without keys, one record folder per call, merged; every reply is kept unchanged. Cellosaurus (CC BY 4.0; cite Bairoch 2018), NIH RePORTER (public NIH data) and ClinVar through NCBI E-utilities each answered zero. The HGNC file is the TP53 and MET subset kept in `tests/replies/variant/clinvar-search-and-section`.

| Call | Source's reply |
|---|---|
| `search cell-line --disease "lung cancer"` | Cellosaurus: no line |
| `search grant --organization "Dana Farber"` | RePORTER: total 0 |
| `search grant --investigator "Janne, Pasi"` | RePORTER: total 0 |
| `search variant --gene TP53 --classification P --source clinvar` | ClinVar: count 0, phrase not found `clinsig p[prop]` |
| `search variant --gene TP53 --classification pathogenic --review-status "3 stars" --source clinvar` | ClinVar: count 0, phrase not found `3 stars[rvst]` |

Added on 2027-01-02, the same way, with openFDA (FAERS and drug labels, public domain) and MyVariant.info:

| Call | Source's reply |
|---|---|
| `search cell-line --disease Melanoma --species "Danio rerio"` | Cellosaurus: no line |
| `search variant --gene TP53 --classification pathogenic --review-status "practice guideline" --source clinvar` | ClinVar: count 0, no phrase not found |
| `search adverse-event Zzqxdrug --exact-term --reaction Diarrhoea --limit 1` | FAERS: none for the made-up drug; Diarrhoea is a reaction term |
| `search adverse-event Zzqxdrug --exact-term --reaction diarrhea --limit 1` | FAERS: none, and diarrhea is no reaction term |
| `search drug --indication "zzqx unlisted" --source openfda-label --limit 1` | openFDA labels: none |
| `search drug zzqxmab --exact-term --indication melanoma --source openfda-label --limit 1` | openFDA labels: none for the made-up product |
| `search adverse-event metformin --exact-term --reaction "loss of appetite" --limit 1` | FAERS: none, and the words are no whole reaction term |
| `search grant --organization MIT --investigator "Robert Langer"` | RePORTER: total 0 |
| `search variant --gene TP53 --protein R175H --condition "skin cancer"` | MyVariant: none |
| `search variant --gene TP53 --protein R175H --review-status "practice guideline"` | MyVariant: none |

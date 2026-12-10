# 1433 probe: combination brands whose rows may lack commas

Live `get drug NAME` for 71 brands of two to six ingredients, run on 2026-12-09 through `scripts/name_probe.py` on main (pm job j59912, e682a0d63) and on the ticket branch (pm job j59879, 8c22b1c32). No brand replies `complete` on one ingredient on the branch. Exforge HCT is the only reply that differs from main, where it was `complete` on hydrochlorothiazide's record with no reason; every other brand was already `partial` with the same record and ingredients.

The ingredients are as the reply's reason names them, in name order; the record opened is the first ingredient's. Esters and prodrug forms keep their names (olmesartan medoxomil, tenofovir alafenamide), as the 1431 salt-list review decided.

| Brand | Main | Branch | Record opened | Ingredients named |
|---|---|---|---|---|
| Exforge HCT | complete | partial | Amlodipine | amlodipine, hydrochlorothiazide and valsartan |
| Tribenzor | partial | partial | Amlodipine | amlodipine, hydrochlorothiazide and olmesartan medoxomil |
| Trikafta | partial | partial | Elexacaftor | elexacaftor, ivacaftor and tezacaftor |
| Symtuza | partial | partial | Cobicistat | cobicistat, darunavir, emtricitabine and tenofovir alafenamide |
| Biktarvy | partial | partial | Bictegravir | bictegravir, emtricitabine and tenofovir alafenamide |
| Genvoya | partial | partial | Cobicistat | cobicistat, elvitegravir, emtricitabine and tenofovir alafenamide |
| Stribild | partial | partial | Cobicistat | cobicistat, elvitegravir, emtricitabine and tenofovir disoproxil |
| Triumeq | partial | partial | Abacavir | abacavir, dolutegravir and lamivudine |
| Atripla | partial | partial | Efavirenz | efavirenz, emtricitabine and tenofovir disoproxil |
| Complera | partial | partial | Emtricitabine | emtricitabine, rilpivirine and tenofovir disoproxil |
| Odefsey | partial | partial | Emtricitabine | emtricitabine, rilpivirine and tenofovir alafenamide |
| Delstrigo | partial | partial | Doravirine | doravirine, lamivudine and tenofovir disoproxil |
| Symfi | partial | partial | Efavirenz | efavirenz, lamivudine and tenofovir disoproxil |
| Trelegy Ellipta | partial | partial | Fluticasone furoate | fluticasone furoate, umeclidinium and vilanterol |
| Breztri | partial | partial | Budesonide | budesonide, formoterol and glycopyrrolate |
| Breztri Aerosphere | partial | partial | Budesonide | budesonide, formoterol and glycopyrrolate |
| Caduet | partial | partial | Amlodipine | amlodipine and atorvastatin |
| Tarka | partial | partial | Trandolapril | trandolapril and verapamil |
| Lotrel | partial | partial | Amlodipine | amlodipine and benazepril |
| Benicar HCT | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and olmesartan medoxomil |
| Diovan HCT | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and valsartan |
| Micardis HCT | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and telmisartan |
| Twynsta | partial | partial | Amlodipine | amlodipine and telmisartan |
| Exforge | partial | partial | Amlodipine | amlodipine and valsartan |
| Azor | partial | partial | Amlodipine | amlodipine and olmesartan medoxomil |
| Hyzaar | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and losartan |
| Avalide | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and irbesartan |
| Atacand HCT | partial | partial | Candesartan cilexetil | candesartan cilexetil and hydrochlorothiazide |
| Tekturna HCT | partial | partial | Aliskiren | aliskiren and hydrochlorothiazide |
| Amturnide | partial | partial | Aliskiren | aliskiren, amlodipine and hydrochlorothiazide |
| Soliqua | partial | partial | Insulin glargine | insulin glargine and lixisenatide |
| Xultophy | partial | partial | Insulin degludec | insulin degludec and liraglutide |
| Ryzodeg | partial | partial | INSULIN ASPART | insulin aspart and insulin degludec |
| Janumet | partial | partial | Metformin | metformin and sitagliptin |
| Jentadueto | partial | partial | Linagliptin | linagliptin and metformin |
| Glyxambi | partial | partial | Empagliflozin | empagliflozin and linagliptin |
| Trijardy XR | partial | partial | Empagliflozin | empagliflozin, linagliptin and metformin |
| Qternmet XR | partial | partial | Dapagliflozin | dapagliflozin, metformin and saxagliptin |
| Evotaz | partial | partial | Atazanavir | atazanavir and cobicistat |
| Prezcobix | partial | partial | Cobicistat | cobicistat and darunavir ethanolate |
| Kaletra | partial | partial | Lopinavir | lopinavir and ritonavir |
| Epzicom | partial | partial | Abacavir | abacavir and lamivudine |
| Trizivir | partial | partial | Abacavir | abacavir, lamivudine and zidovudine |
| Descovy | partial | partial | Emtricitabine | emtricitabine and tenofovir alafenamide |
| Truvada | partial | partial | Emtricitabine | emtricitabine and tenofovir disoproxil |
| Cimduo | partial | partial | Lamivudine | lamivudine and tenofovir disoproxil |
| Dovato | partial | partial | Dolutegravir | dolutegravir and lamivudine |
| Juluca | partial | partial | Dolutegravir | dolutegravir and rilpivirine |
| Cabenuva | partial | partial | Cabotegravir | cabotegravir and rilpivirine |
| Vytorin | partial | partial | Ezetimibe | ezetimibe and simvastatin |
| Nexlizet | partial | partial | Bempedoic acid | bempedoic acid and ezetimibe |
| Duexis | partial | partial | Famotidine | famotidine and ibuprofen |
| Vimovo | partial | partial | Esomeprazole | esomeprazole and naproxen |
| Consensi | partial | partial | Amlodipine | amlodipine and celecoxib |
| Prestalia | partial | partial | Amlodipine | amlodipine and perindopril |
| Byvalson | partial | partial | Nebivolol | nebivolol and valsartan |
| Entresto | partial | partial | Sacubitril | sacubitril and valsartan |
| Stalevo | partial | partial | Carbidopa | carbidopa, entacapone and levodopa |
| Dutoprol | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and metoprolol |
| Lopressor HCT | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and metoprolol |
| Tenoretic | partial | partial | Atenolol | atenolol and chlorthalidone |
| Ziac | partial | partial | Bisoprolol | bisoprolol and hydrochlorothiazide |
| Zestoretic | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and lisinopril |
| Lotensin HCT | partial | partial | Benazepril | benazepril and hydrochlorothiazide |
| Vaseretic | partial | partial | Enalapril | enalapril and hydrochlorothiazide |
| Maxzide | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and triamterene |
| Aldactazide | partial | partial | Hydrochlorothiazide | hydrochlorothiazide and spironolactone |
| Beyaz | partial | partial | Drospirenone | drospirenone, ethinyl estradiol and levomefolate |
| Safyral | partial | partial | Drospirenone | drospirenone, ethinyl estradiol and levomefolate |
| Suprep | partial | partial | Magnesium sulfate | magnesium sulfate, potassium sulfate and sodium sulfate |
| Plenvu | partial | partial | Ascorbic acid | ascorbic acid, polyethylene glycol 3350, potassium chloride, sodium ascorbate, sodium chloride and sodium sulfate |

Names of several words stayed whole in every row that holds one: insulin glargine, insulin degludec and insulin aspart (Soliqua, Xultophy, Ryzodeg), bempedoic acid (Nexlizet), ethinyl estradiol (Beyaz, Safyral), magnesium, potassium and sodium sulfate (Suprep), and ascorbic acid, polyethylene glycol 3350, potassium chloride, sodium ascorbate and sodium chloride (Plenvu).

Seen and left as it is: Prezcobix names "darunavir ethanolate", a solvate word the salt list does not hold, where Symtuza's rows give darunavir. It is the same on main, and is a salt-list question, not the split rule.

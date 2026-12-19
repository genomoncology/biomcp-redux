# drug/fda-crl replay fixtures

Live public openFDA (`/transparency/crl.json`, `/drug/drugsfda.json`, `/drug/label.json`) and MyChem (`mychem.info`) responses recorded unchanged on 2026-12-19 with `scripts/fill_replays.py --replace`.

- `fda-crl`: tolebrutinib (NDA 219624, dated 12/23/2025, 23,940 characters = 4 fragments), NDA 219624, BLA 125845 / BL 125845, Genzyme company search, imatinib (no CRL), and `limit=1` dataset currency probe.
- `drugsfda`, `mychem`, `openfda-label`: drug-name widening for tolebrutinib and imatinib, plus Drugs@FDA misses for tolebrutinib and NDA219624.
- Terms: openFDA CC0 1.0 public domain dedication with standard third-party exceptions (`https://open.fda.gov/terms/`, `https://open.fda.gov/license/`).

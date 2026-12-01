# Hefiya and Drugs@FDA market names

The keyless `biomcp --record` call `get drug Hefiya markets --source drugsfda` recorded these replies on 2026-12-01 in pm job j52339. The request URL and HTTP status are in each recording. The request for `Humira` was captured separately as a keyless native GET and wrapped for replay with its body unchanged.

| Source and request | HTTP status | Native result |
| --- | --- | --- |
| Drugs@FDA exact brand or active ingredient `Hefiya` | 404 | `NOT_FOUND`, zero results |
| Drugs@FDA exact brand or active ingredient `ADALIMUMAB` | 200 | 11 applications, including `HUMIRA`, `BLA125057`, `Prescription` |
| Drugs@FDA exact application `BLA125057` | 200 | `HUMIRA`, `BLA125057`, `Prescription` |
| Drugs@FDA exact brand or active ingredient `Humira` | 200 | `HUMIRA`, `BLA125057`, `Prescription` |
| openFDA labels exact brand or generic name `Hefiya` | 404 | `NOT_FOUND`, zero results |
| MyChem.info query `Hefiya` | 200 | Zero hits |
| MyChem.info native ChEMBL fields for `Hefiya` | 200 | ChEMBL record `CHEMBL1201580` supplies the preferred name `ADALIMUMAB` |

The [openFDA data license](https://open.fda.gov/license/) dedicates the FDA data here to the public domain under CC0. The MyChem.info recordings keep the zero-hit reply and the [ChEMBL](https://www.ebi.ac.uk/chembl/) record under [CC BY-SA 3.0](https://chembl.github.io/chembl-licensing/), as served through MyChem.info. Both sources' recorded bodies are unchanged. BioMCP's complete-name filter keeps one of the 11 applications for `ADALIMUMAB`.

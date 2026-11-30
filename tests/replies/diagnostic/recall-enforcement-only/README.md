# Enforcement-only device recall

These keyless openFDA replies were recorded with `biomcp --record` on 2026-11-30 in job j50702. The Class I search offered `get diagnostic Z-0409-2027 --source fda-device-recall` first. The exact recall lookup returned HTTP 404 and the exact enforcement lookup returned HTTP 200.

The committed replies retain the native counts, dataset dates, recall identifiers, product codes, recall status and enforcement classification, initiation responsibility and classification and report dates. Other fields, including firm, product, reason, distribution and lot text, were omitted. Source [license](https://open.fda.gov/license/) and [terms](https://open.fda.gov/terms/).

| Request | HTTP status | Recorded file bytes | SHA-256 of the recorded file |
| --- | --- | --- | --- |
| Search join on three recall numbers | 200 | 23002 | `e8681eae90cd1200ebac314f1b8cf9616b960048be4080049a1a4fe8688e8400` |
| Class I enforcement search | 200 | 100236 | `2e7445cf3f6745dd5f3c707389fae3a52236bada1d8896c58259de181574ad31` |
| Exact recall lookup for `Z-0409-2027` | 404 | 512 | `64a4225cc359261ec88fc40391fb8c5a1dadbb34cfbcbaa0fedd833ccbe8409c` |
| Exact enforcement lookup for `Z-0409-2027` | 200 | 92655 | `f17d015f4a4e7822824120c662f9f4cdd14ffdf8d2db53f2adea6fc59bc6a28d` |

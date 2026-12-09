# Exact condition in another letter case

BioMCP recorded these ClinicalTrials.gov replies live with `--record`. The exact-condition search for `breast cancer` found no trials, because the registry's exact operator matches letter case. The broad condition search read for registered spellings returned 100 of 17,086 rows, among them rows registering `Breast Cancer`, and the exact search over `breast cancer` and `Breast Cancer` returned 13,705, the same count as the exact search for `Breast Cancer` alone. The broad and exact searches for `qqzx unregistered condition` returned nothing.

The search replies were edited in one way: the registry's `nextPageToken` was removed, because the secret scan reads these random cursors as keys and this case never asks for a second page. Every other byte is as recorded.

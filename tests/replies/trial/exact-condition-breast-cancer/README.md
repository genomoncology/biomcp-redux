# Breast cancer exact condition follow-up

BioMCP recorded both ClinicalTrials.gov replies live with `--record` in job j50774. The broad search for `breast cancer` returned five rows; the first registers `Breast Neoplasms` and `Mammaplasty`, and the second registers `Breast Cancer`. Running the emitted exact-condition command for `Breast Cancer` returned 13,682 matches. The replay uses the version reply captured with the broad search.

Both search replies were edited in one way: the registry's `nextPageToken` was removed, because the secret scan reads these random cursors as keys and this case never asks for a second page. Without the token the replay reads each page as the last one. Every other byte is as recorded.

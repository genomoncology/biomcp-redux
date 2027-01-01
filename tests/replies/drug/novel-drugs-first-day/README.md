# Drugs@FDA novel drugs by any original submission of the first day

Recorded unchanged on 2027-01-01 with `biomcp --record`. The publisher's Drugs@FDA dataset date was 2026-12-29.

- `search drug --source drugsfda rydapt --novel-drugs` and the same search for midostaurin: MyChem.info resolves the name, then Drugs@FDA returns NDA207997. FDA approved its ORIG-1 (Efficacy) and ORIG-2 (Type 1 - New Molecular Entity) on April 28, 2017.
- `search drug --source drugsfda belviq --novel-drugs`: Drugs@FDA has no application for the name.
- `search drug --source drugsfda --approved-from 2017-04-28 --approved-to 2017-04-28 --novel-drugs`: the NDAs and BLAs with a submission dated on that day.

# 1496 — TP53 R213X gives the same variant as R213* every night

Status: OPEN.

## Outcome

`biomcp get variant "TP53 R213X"`, with X for stop as clinicians write it, gives the same answer as `TP53 R213*` and `TP53 p.Arg213Ter`: the one ClinVar variant clinvar:43590. It does so every night, whether or not MyVariant answers in time. `search variant --gene TP53 --protein R213X` either accepts X for stop or refuses it with a message a person can act on. Today the error offers "A validated canonical ProteinQuery string" as the valid value.

## Why

The nightly live check (m5:831, at core main 8b1ff03) failed its same-question sweep on one group, `variant.get.tp53-r213`:
- Every other spelling resolved to CA000301.
- `TP53 R213X` came back unresolved with ten ClinVar RCV and VCV candidates, and MyVariant was marked deadline-exceeded.

The case `tests/cases/same-question/variant-clinvar-names.yaml` records the expected answer: "ClinVar files R213X for TP53 under one variant, clinvar:43590; this answer is that record."

## Starts from

- The nightly log in Relay question 1577.
- The variant name resolution path for gene-plus-protein input, and where X for stop is or isn't read.
- The ClinVar name path, which returned candidates instead of one record.
- The `--protein` parser and its usage error text.

Find out first whether this is a timing flake or a real miss: run the group live a few times in a focused job with `scripts/same_question_sweep.py`.

## Keeps

The other spellings' answers; every deadline and pace; no check, limit or allow list loosened.

## Proof

- The same-question group passes live, repeatedly, in a focused job.
- A replay case for R213X when MyVariant times out, if that path is the cause.
- The `--protein` usage error, or X accepted, with a case.
- The fast check.

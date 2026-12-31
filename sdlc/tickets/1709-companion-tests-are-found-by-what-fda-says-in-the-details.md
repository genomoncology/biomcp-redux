# 1709 — Companion tests are found by what FDA says in the details

Status: OPEN.

Milestone: after 1.1
Reader: yes, because a companion test left out would read as none.

## Outcome

A search of FDA's companion diagnostics finds a test that FDA's list ties to the drug or marker, wherever in the row FDA says it, and the reply names the column.

## Why

Three searches still answer zero, in 1.0.3 and after ticket 1699, although the list holds the test:

- `biomcp search diagnostic --source fda-cdx --name 'Opdivo Qvantig'`, and `--name 'nivolumab and hyaluronidase'`. The list prints `QVANTIGTM` and leaves nivolumab out of the second parenthesis. The test is P150025/S018.
- `--name Opdivo --biomarker MSI-H`. P250005 (Idylla CDx MSI Test) says MSI-H only in the biomarker details.
- `--biomarker HER2-low`. P990081/S047 for Enhertu says HER2-low only in the biomarker details.

## Proof

The three calls find those rows, with the column named. HER2-low finds neither the HER2-positive nor the HER2-ultralow rows. No other marker or drug name printed in the list finds a row that a reader wouldn't expect.

## Where this stands

For 1.0.5. Found by the outside review of ticket 1699.

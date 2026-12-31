# BioMCP development

Read `README.md` for current behavior and `sdlc/plan.md` for the release plan.

Keep credentials out of Git. Respect source redistribution terms. Run about three build-machine jobs per ticket, never a build or test on the coordination host: the targeted test red, then green with every focused target (including `make docs-check` for documentation and release metadata changes) in one combined job, then the full check once on the final tip; run more only for a question you name. Submit them with the job command your brief gives you. Landing runs `make landing-gate`; never run it yourself.

`crates/biomcp-adapters/src/drug_table/` says which drug a name means, from a table whose rules all live in `scripts/drug_table.py`. No command asks it yet; each one that moves to it loses its own way of deciding.
Refresh it with `python3 scripts/drug_table.py build FOLDER --download`, never by hand; a release refuses sources older than two months.

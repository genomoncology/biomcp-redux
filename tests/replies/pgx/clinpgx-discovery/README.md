Synthetic: clinpgx

Authored replay rows exercise ClinPGx request selectors and paging. The gene-less example uses the public accession, rsID, drug and level identified in the source reach census. Other fields and rows are synthetic.

The HGNC replies reuse the captured NUDT15 and CYP2C9 rows from the trial variant-codon replay and the withdrawn-table header from the trial gene replay. The subset retains the capture timestamps. The NUDT15 ClinPGx row and drug no-match reply are authored fixtures.

ClinPGx matches drug names case-sensitively. The CPIC drug replies are authored: warfarin, in either case, carries the public ClinPGx accession PA451906, as CPIC's drug table records it, and the other names have no CPIC row. The ClinPGx no-match reply copies the source's 404 body shape. The Platinum compounds row is authored; its chemical accession is public.

The rs999999999 reply is an authored missing-endpoint 404. It has no acquisition timestamp or simulated delay.

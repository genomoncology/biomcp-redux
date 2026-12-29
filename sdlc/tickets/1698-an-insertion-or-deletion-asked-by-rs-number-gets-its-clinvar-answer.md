# 1698 — An insertion or deletion asked by rs number gets its ClinVar answer

Status: COMPLETE.
Landed: 43effb3ee05a445a29aa3336563be41e7bbe78e9

Milestone: 1.0.4

## Outcome

A known insertion or deletion asked by its rs number gets its ClinVar answer.

## Why

With 1.0.3, `get variant rs113993960 clinvar` (CFTR F508del) and `rs80357906` (BRCA1) come back `partial` without a ClinVar record. So do BRCA1 rs80357914, GJB2 rs80338939, HEXA rs387906309 and NOD2 rs2066847. ClinVar's own search finds each of them. `get variant "CFTR F508del" clinvar` finds its 134 records. Six single-letter lookups returned records, but the review found that an answer can belong to a different change.

## Cause

MyVariant sometimes omits the number, gives a nearby change's number or names a record for several changes together. A shared rs number cannot establish which allele the record describes.

## Change

Check the allele in the ClinVar archive for every MyVariant candidate reached by rs number or genomic coordinate. Use the same decision in every section, in the coordinate offered as a next step and in `variant assertions`. Keep each candidate separate.

## Where this stands

The third review found two regressions in fd93023c49. The earlier examples did not include a single change filed as a haplotype, or a slow ClinVar check alongside several independent predictions.

- Count the SimpleAllele entries inside the haplotype. Compare one allele on its own merits. Only a genotype or at least two alleles prove several changes.
- Start the archive check alongside sections that already have their identifiers. When ClinVar is optional, cap the entire check at three seconds from that shared start. Keep unverified MyVariant numbers with a notice. A failed optional check alone leaves the status unchanged, including for ERepo assertions.
- Stop on the first timeout or refusal, including an unsuccessful refresh that returned an expired copy. Only the check opts out of automatic HTTP retries. A section that needs a CAid from the comparison can use it once the search finishes.

### Third review evidence

The only fresh public reads for this revision covered the five CYP2C19 inputs. Each linked archive contains one SimpleAllele. Replaying the replies through 1.0.3 and the patched debug executable returned the same five records. For rs7902257 the rejected executable dropped 633851 and answered partial. Both 1.0.3 and the patched build answered complete.

| Input | CYP2C19 allele | ClinVar record retained |
| --- | --- | --- |
| rs7902257 | *27 | [633851](https://www.ncbi.nlm.nih.gov/clinvar/variation/633851/) |
| rs6413438 | *10 | [39353](https://www.ncbi.nlm.nih.gov/clinvar/variation/39353/) |
| rs58973490 | *11 | [633845](https://www.ncbi.nlm.nih.gov/clinvar/variation/633845/) |
| rs17879685 | *13 | [633846](https://www.ncbi.nlm.nih.gov/clinvar/variation/633846/) |
| rs118203756 | *23 | [634042](https://www.ncbi.nlm.nih.gov/clinvar/variation/634042/) |

With ClinVar delayed, all five commands below matched the status and result of 1.0.3. Each reply also reported one skipped ClinVar check with a deadline notice.

- `get variant rs121913529 predict population` kept predictions for all three KRAS changes. The rejected build lost all three. Population still requires a single allele, so both 1.0.3 and the corrected reply are partial. The identity and archive are recorded. Predictor scores use the repository's synthetic values to respect redistribution terms.
- `get variant rs1799963` kept F2, CA325636 and [13310](https://www.ncbi.nlm.nih.gov/clinvar/variation/13310/). The rejected build answered partial. The reply is complete again. The original HTTP capture was unavailable. The replay projects the identifiers and both coordinates from the saved ClinVar summary, as documented next to the fixture.
- `get variant rs745965536 erepo` and `variant assertions rs745965536 --source erepo` kept PCER000014120. The assertions command for rs1555844416 kept PCER000014346. All three changed from partial in the rejected build back to complete.

### Checks from the third review

The MyVariant build and hotspots tests now serve the existing recorded BRAF archive and check for a single archive request. The rs334 stale-cache test expires its entries within the 30-day retention window. Expiring them in 1970 let the first successful archive refresh prune the expired search. The content-type list now includes the comparison result.

The rs1114167641 recording contained a 429 followed by a 200 for [2687553](https://www.ncbi.nlm.nih.gov/clinvar/variation/2687553/). The success case uses the recorded 200 and still checks all three PTEN records. The refusal case replays the original sequence with the caller field removed and checks that the first refusal stops the lookup.

The final job passed all 234 cases selected by `variant clinvar`, the ten replay comparisons above, all four query refusal tests, and the eight active ratchets (52 ignored by the target). Workspace Clippy with warnings denied and the formatting check passed. Only the ticket changed afterward. The larger live comparison below belongs to the earlier revision. No performance measurements or further live comparison were made.

## Proof for fd93023c49

The live comparison ran 111 distinct commands with empty caches on both 1.0.3 and fd93023c49. It included the 60 recorded rs numbers below, the additional 20 from review and 31 other calls covering the reviewed commands and six original examples. Each comparison used the candidate's own genomic spelling, ClinVar identifiers, displayed archives, selected versions and choices in the assertions reply. All 222 calls returned replies. Neither build reported a failed source in this comparison.

### Comparison rule

BioMCP keeps a MyVariant number when the comparison is inconclusive and explains that it could not confirm the match. A different allele or a record for several changes disqualifies a supplied number. Only a confirmed match can supply a replacement. The same decision governs each section and assertions. A follow-up that would restore a rejected number through an unchecked search or registry lookup is omitted.

The six original rs numbers recovered their records. Of the first 60 inputs, 14 changed as listed below. Of the additional 20, 16 retained the same records. The other four recovered missing records for rs387906315 (4302), rs80338943 (17014), rs180177102 (126609 and 402294) and rs121908746 (35838, 38493, 53432, 618909 and 1330010).

### Every record removed from a candidate

Ten calls dropped an association with one of seven records. ClinVar's archive identifies each haplotype and its two members. For the duplications the GRCh38 SequenceLocation gives a length of one base, while each candidate duplicates two bases. A shift in position alone never disqualifies an allele.

| Input | ClinVar record shown by 1.0.3 | Evidence and result |
| --- | --- | --- |
| rs429358 | [440870](https://www.ncbi.nlm.nih.gov/clinvar/variation/440870/) | APOE c.[388T>C;478C>T] includes a second substitution. The single change gets [17864](https://www.ncbi.nlm.nih.gov/clinvar/variation/17864/). |
| rs769452 | [441268](https://www.ncbi.nlm.nih.gov/clinvar/variation/441268/) | APOE c.[137T>C;388T>C] combines two substitutions. The requested c.137T>C gets [242765](https://www.ncbi.nlm.nih.gov/clinvar/variation/242765/). |
| rs334, its GRCh38 T>A coordinate and the assertions choices | [446730](https://www.ncbi.nlm.nih.gov/clinvar/variation/446730/) | HBB c.[20A>T;220G>A] combines two substitutions. All three calls now give [15333](https://www.ncbi.nlm.nih.gov/clinvar/variation/15333/) for T>A. |
| rs387906544 | [15762](https://www.ncbi.nlm.nih.gov/clinvar/variation/15762/) | HBA1 c.[235A>G;239C>G] combines two substitutions. The single change has no direct classification here. |
| rs2051500205 with `clinvar` and with `clinvar erepo` | [17677](https://www.ncbi.nlm.nih.gov/clinvar/variation/17677/) | BRCA1 c.5266dup is one base. Both calls now give [988271](https://www.ncbi.nlm.nih.gov/clinvar/variation/988271/) for c.5266_5267dup. |
| rs1555615581, second candidate | [1697588](https://www.ncbi.nlm.nih.gov/clinvar/variation/1697588/) | NF1 c.3974+49dup is one base. The two-base duplication has no matching record. |
| rs764472102 | [2700705](https://www.ncbi.nlm.nih.gov/clinvar/variation/2700705/) | POT1 c.1006+8dup is one base. The two-base duplication has no matching record. The deletion gets [475011](https://www.ncbi.nlm.nih.gov/clinvar/variation/475011/). |

A separate check of nested identifiers found [17864](https://www.ncbi.nlm.nih.gov/clinvar/variation/17864/) inside the removed rs769452 haplotype. That member describes c.388T>C at chr19:g.44908684, a different position from chr19:g.44907853. It remains the correct answer for rs429358. No other ClinVar record from 1.0.3 disappeared.

### Second review of 9092e8e8b1

In `clinvar/allele.rs` lines 81–125 missing evidence and a proven mismatch returned the same answer. In `variant/stated.rs` lines 188–201 that answer removed a number. The first 60 inputs missed the shifted BRCA1 deletions, mitochondrial spellings on GRCh37 and an insertion containing unknown bases.

- Both builds returned 267587 and 3337589 for the BRCA1 deletions. ClinVar's SequenceLocation gives the exact requested intervals. Both returned 9641, 9708 and 689856 on GRCh37 using the shared mitochondrial reference.
- Both returned 1439476 for rs2103121762. The new reply stays complete and flags the unknown bases. It also keeps 375475 for C>R on rs121908761 with a notice.
- Both returned exactly VCV000037123.111 and VCV000128042.178 when those versions were requested. Both returned PCER000014120 and PCER000014346 for rs745965536 and rs1555844416. Delayed ClinVar replays also kept those ERepo assertions and named the failure.
- The raw MyVariant search still returns 1697588, and `get variant CA1139665561` still repeats 17677 in MyVariant's identifiers. The corrected candidates no longer suggest those commands.
- The rs334 refusal test first populated a replay cache, expired the ClinVar entries and retried against the delayed search. The reply disclosed the failed refresh and stale data. A usage error cannot carry that information, so the reply withholds the choices.

### Checks

The first focused run exposed a GRCh37 error in the existing component fixture. ClinVar 13961 says A>T at the same position where another candidate says A>G. The comparison now recognizes a different substitution on a shared accession and position even when the canonical SPDI is on the other assembly. All 15 focused cases, four refusal tests, formatting, Clippy with warnings denied for both changed crates and the structural contract passed. The cache tests ran with the physical temporary directory because the replay cache rejects a symlink in any ancestor. The rejected build had no cached executable, so it was not rebuilt for a separate red run.

The Rust sources and tests checked here were those of fd93023c49. The live comparison used the debug executable from that run. `make docs-check` passed on a temporary Git snapshot with the same code and release note. Only this ticket changed afterward. The optimized build was stopped before completion. The full suite and landing gate were not run.

### What is left

- The assertions path still searches the old rs80359352 after a merge. The section lookup can find 9322 under rs80359351. Version 1.0.3 missed it on both paths.
- Bare rs199474657 and rs2148982736 lookups still miss the ClinVar-only candidates recovered with the section. Version 1.0.3 missed them in both forms.
- For rs387906544 the [15762](https://www.ncbi.nlm.nih.gov/clinvar/variation/15762/) haplotype supplied by 1.0.3 is excluded. The single change is an included-only record [242709](https://www.ncbi.nlm.nih.gov/clinvar/variation/242709/) and is still missing.

### Comparison inputs

Additional inputs are rs121913529, rs121913488, rs28935487, rs28940892, rs121918398, rs63751273, rs113993961, rs587776522, rs80359550, rs555607708, rs1085307110, rs748531024, rs879254967, rs1555487528, rs80359871, rs776752313, rs387906315, rs80338943, rs180177102 and rs121908746.

## Earlier evidence for 9092e8e8b1

The archive check uses the first assembly on which both sources state the change, GRCh38 before GRCh37.
The number-only shortcut and the conversion of positions between assemblies are gone.
The six original examples, review cases and delayed search pass against recorded replies.

### Findings from review

The first version at 7a335b1af2 was rejected. In `crates/biomcp-query/src/variant/stated.rs` lines 31–60 and 119–152 a missing identifier controlled whether the lookup ran and a failed match left the original number in place. The original cases checked recovered records but missed a wrong number with no replacement and the command offered for a corrected candidate.

- On 1.0.3 the six above missed their records. The first recording found rs113993960 7105, rs80357906 17677, rs80357914 17662 and 55667, rs80338939 17004 and 94392, rs387906309 3889 and rs2066847 4691.
- On 1.0.3 the duplication in rs1555615581 got another change’s [1697588](https://www.ncbi.nlm.nih.gov/clinvar/variation/1697588/) and the duplication in rs764472102 got [2700705](https://www.ncbi.nlm.nih.gov/clinvar/variation/2700705/). Neither belongs there. The deletion in rs764472102 should get 475011.
- On 1.0.3 rs2051500205 returned 17677 with both `clinvar` and `clinvar erepo`. Both should return [988271](https://www.ncbi.nlm.nih.gov/clinvar/variation/988271/). Only the first revision disagreed between sections.
- On 1.0.3 rs334 T>A and its next step `get variant 'chr11:g.5227002T>A' --build GRCh38` gave 446730 instead of [15333](https://www.ncbi.nlm.nih.gov/clinvar/variation/15333/). T>G keeps 15175 and T>C has no record. rs429358 gave 440870 instead of [17864](https://www.ncbi.nlm.nih.gov/clinvar/variation/17864/). Both incorrect records describe multiple changes.
- On GRCh37, 1.0.3 missed 1704857 for rs2503810813 but kept one candidate. The first revision created a second candidate and made `variant assertions` ambiguous. Compare the first assembly both sources supply, GRCh38 then GRCh37.
- A failed rs334 search could be lost behind an ambiguity error in the first revision. This follows from inspection, not an observed outage on 1.0.3. Preserve the failure and offer no unchecked record as a choice.

### Scope

The ClinVar adapter’s archive decoder, summary fields and allele comparison, the variant query’s identity, section, paging and assertion paths, the variant identity feature and its cases and saved replies, and release notes. Keep explicitly requested archive lookups independent. The first revision also recovered some ClinGen numbers used by CIViC and the Evidence Repository. Population, predictions, conservation, COSMIC and AlphaGenome still require their own coordinates.

The rs113488022 checks also cover the existing paging, identifier spelling, component labels, CLI and MCP assertion guidance and identifier form recordings. Those paths now read the archive before showing a number. In the synthetic component fixture MyVariant gives 13961 to all three candidates. The [ClinVar record](https://www.ncbi.nlm.nih.gov/clinvar/variation/13961/) identifies A>T. The component check keeps the number there and leaves it off A>G.

The rs1555615581 call supplies the first concrete example for `--candidate-offset`. The generated command reference in `docs/reference/commands.md` and `site/src/data/help.json` must use that example.

Existing variant replays now include the ClinVar responses needed when a different section displays an identifier.

### Comparison with the release

Each of 60 rs numbers from variant recordings on main at 920b4f3b20 was asked live with `get variant RS clinvar` in the released 1.0.3 executable and this branch, using separate empty caches. The comparison pairs records by the candidate's genomic spelling, so a change in candidate order does not count. The links below open ClinVar's records. Where the site asked for a browser check, the public ClinVar VCV archive supplied the record's genomic HGVS and dbSNP cross-reference. The check uses ClinVar's written genomic name independently of the comparison of bases in BioMCP.

| Input | Candidate on GRCh38 | 1.0.3 | Checked record and ClinVar's own change |
| --- | --- | --- | --- |
| rs429358 | chr19:g.44908684T>C | [440870](https://www.ncbi.nlm.nih.gov/clinvar/variation/440870/) includes a second change | [17864](https://www.ncbi.nlm.nih.gov/clinvar/variation/17864/) APOE c.388T>C |
| rs769452 | chr19:g.44907853T>C | [441268](https://www.ncbi.nlm.nih.gov/clinvar/variation/441268/) includes a second change | [242765](https://www.ncbi.nlm.nih.gov/clinvar/variation/242765/) APOE c.137T>C |
| rs80357914 | chr17:g.43124028CT[1] | none | [17662](https://www.ncbi.nlm.nih.gov/clinvar/variation/17662/) BRCA1 c.68_69del |
| rs80357914 | chr17:g.43124028CT[3] | none | [55667](https://www.ncbi.nlm.nih.gov/clinvar/variation/55667/) BRCA1 c.68_69dup |
| rs80357783 | chr17:g.43124031dup | none | [37691](https://www.ncbi.nlm.nih.gov/clinvar/variation/37691/) BRCA1 c.66dup |
| rs397509303 | chr17:g.43124035dup | none | [55651](https://www.ncbi.nlm.nih.gov/clinvar/variation/55651/) BRCA1 c.62dup |
| rs80357906 | chr17:g.43057065dup | none | [17677](https://www.ncbi.nlm.nih.gov/clinvar/variation/17677/) BRCA1 c.5266dup |
| rs2051500205 | chr17:g.43057062_43057063dup | [17677](https://www.ncbi.nlm.nih.gov/clinvar/variation/17677/) duplicates one base | [988271](https://www.ncbi.nlm.nih.gov/clinvar/variation/988271/) BRCA1 c.5266_5267dup |
| rs113993960 and its merged rs199826652 | chr7:g.117559592_117559594del | none | [7105](https://www.ncbi.nlm.nih.gov/clinvar/variation/7105/) CFTR c.1521_1523del |
| rs3064744 and its merged rs8175347 | chr2:g.233760235TA[6] | none | [549830](https://www.ncbi.nlm.nih.gov/clinvar/variation/549830/) six TA repeats |
| rs3064744 and its merged rs8175347 | chr2:g.233760235TA[8] | none | [12275](https://www.ncbi.nlm.nih.gov/clinvar/variation/12275/) eight TA repeats |
| rs3064744 and its merged rs8175347 | chr2:g.233760235TA[9] | none | [549829](https://www.ncbi.nlm.nih.gov/clinvar/variation/549829/) nine TA repeats |
| rs3064744 and its merged rs8175347 | chr2:g.233760235TA[10] | none | [1923012](https://www.ncbi.nlm.nih.gov/clinvar/variation/1923012/) ten TA repeats |
| rs35054928 | chr10:g.121580919del | none | [1659816](https://www.ncbi.nlm.nih.gov/clinvar/variation/1659816/) FGFR2 c.109+12791del |
| rs5927699 | chrX:g.31195692T>C | none | [5037874](https://www.ncbi.nlm.nih.gov/clinvar/variation/5037874/) DMD c.9807+8269A>G |
| rs5972333 | chrX:g.31195686T>C | none | [5037875](https://www.ncbi.nlm.nih.gov/clinvar/variation/5037875/) DMD c.9807+8275A>G |

Records changed for 14 of 60 inputs. The other 46 kept the same records. The first comparison also caught a lost record for rs121908761. Both sources say `C>R` for [375475](https://www.ncbi.nlm.nih.gov/clinvar/variation/375475/). The substitution comparison now checks the exact letter, without treating it as either alternative. The two builds both returned 375475 on the repeat call. The registry timed out on 1.0.3 for rs147021911 but both builds showed ClinVar 412519.

<details>
<summary>All 60 recorded rs numbers</summary>

rs814573, rs429358, rs28909982, rs121434568, rs113488022, rs28934571, rs74517255, rs397516436, rs76763715, rs80357914, rs1801133, rs3918290, rs2552278873, rs886040309, rs80357783, rs1555600897, rs397509303, rs1555600909, rs113993960, rs1800112, rs6025, rs3731249, rs1057519816, rs121913377, rs8175347, rs199826652, rs4134713, rs3064744, rs1801711, rs121917919, rs2981582, rs80357906, rs2051500205, rs1753477498, rs41293459, rs35054928, rs2128958701, rs981824621, rs1794851612, rs28934578, rs1286563734, rs397516897, rs121908761, rs61752717, rs1555458284, rs12777823, rs769452, rs200362242, rs80282562, rs1057519848, rs121913388, rs5927699, rs5972333, rs2147620869, rs767459304, rs121913227, rs2135806231, rs147021911, rs2469338246, rs1160184503

</details>

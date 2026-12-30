# 1717 — A label's numbered part is found or said to be unread

Status: COMPLETE.
Landed: af90b03439cefa345b5a22ca69d65384929d8e06

## Problem

`get drug Jemperli --section label --source openfda-label --label-section clinical_studies:14.2` answers `complete` and says that the label has no subsection 14.2. The text is there. The same with Opdivo 14.8. Datroway 14.2 and Ziihera 14.1 work. An agent concludes that the trial isn't in the label. Seen on 1.0.3 and in the 1.0.4 candidate, December 29, 2026.

## Wanted

- Find out how the numbers stand in openFDA's text for the labels that fail, and read them.
- When a number stands in the section's text but its bounds can't be told, the reply says that, is `partial`, and offers the call that reads the whole section.
- "Has no subsection" only when the number is nowhere in the section, with the numbers that are there.

## Proof

Jemperli 14.2, Opdivo 14.8, Datroway 14.2, Ziihera 14.1, and every numbered subsection of the clinical studies of 30 cancer labels: each opens with its own text, begins at its own heading and ends before the next.

Milestone: 1.1.

## Where this stands

Read openFDA numbered parts after flattened figures and tables and offer the whole field when a number cannot be bounded.
Remove false absence claims and cuts at unrelated decimal values.
Compare both ends of each clinical studies part against DailyMed titles on 30 recorded cancer labels, including the four examples.

The boundary check in `openfda_label/subsection.rs:94` assumes punctuation or a narrow table ending. Jemperli prints Figure 3 and Opdivo a filename before the requested number. Datroway and Ziihera return text but overrun the next heading. The existing synthetic drug case covers repeated headings and children but misses figures, study identifiers, table percentages, lowercase dMMR, and inline references. Change the adapter's subsection and page readers, the query's openFDA label section response and drug cases and recordings. DailyMed has explicit section spans. The separate Drugs@FDA PDF reader uses its contents list.

The installed command reproduced the two false absences. On the branch baseline, Jemperli 14.1 returned three fragments instead of two. The new case checks 138 headings against the same revisions at DailyMed, using offsets and final fragment lengths from the openFDA strings. A separate comparison reassembled all pages and matched every character. The first ten checked by eye were Jemperli, Opdivo, Datroway, Ziihera, Keytruda, Tecentriq, Imfinzi, Yervoy, Libtayo and Bavencio. The others were Enhertu, Trodelvy, Kadcyla, Herceptin, Perjeta, Tagrisso, Alecensa, Xalkori, Lynparza, Zejula, Talzenna, Ibrance, Kisqali, Verzenio, Cabometyx, Lenvima, Votrient, Nexavar, Braftovi and Tafinlar.

The reader keeps source order. It uses the printed clinical studies parent to reject unrelated decimals and checks for title words after unpunctuated breaks. Entresto supplied an extra control for a table cell followed by RR and an equals sign. A number mentioned only in a reference or measurement now gives a partial reply with a whole-section call. A missing number lists the recognized numbers. No glued or reordered headings appeared in the 30. Flattened text cannot prove every possible boundary. The cohort uses single-part fields, excluding Rubraca, which repeats text across parts.

### Review follow-up

The first change let an unpunctuated number with title words compete directly with an established heading. In Taltz, a later 14.3 in a table displaced the true end of 14.2. In Ozempic and Beizray an earlier copy competed with a heading at the start of another source part. Victoza, Retevmo, Zavzpret and Ubrelvy supplied table numbers out of order. Welireg starts a heading with lowercase von, and Zoloft prints 2.2 after a dosage table. Keep the original headings, add only unique study numbers in sequence, and use the extra evidence in other chapters only to list numbers. Check the recorded cases, compare the 30 and 37 labels with DailyMed and repeat the 2,000-label sweep.

The wider check found range endpoints in Rozlytrek, consecutive decimal cells in Arimidex and a final cell before a figure caption in Lucamzi and Byooviz. The last two already open a table value on the older reader. Add those recorded controls. Put the ordering rule in `openfda_label/subsection/sequence.rs` so recognizing a candidate and choosing between candidates stay separate.

The recorded cases also cover two competing starts at Dexilant 14.3, a true heading after decimal cells at Doxil 14.2, and the boundary just before a repeated Ozempic 14.3. The number list is separate from the text boundaries. It can include a number that competes or follows a figure after a numbering gap, as in Ozempic 12.6. It does not open such a part.

The sweep compared the Rust heading readers from 1.0.3 and this branch on the same 2,000 openFDA records. For each number locatable by its DailyMed title, compare the start and next heading in the same source part. Of 3,730 comparable study parts, 2,103 were right before and 3,685 after. All previously correct bounds stayed identical. The two formerly returned 14.5 table cells now report unclear. The 37-label comparison rose from 76 to 146 of 148, with Eliquis and Ozempic 14.1 still ambiguous. The 30-label comparison reached 138 of 138. Across 1,121 other chapter parts, 1,023 remained right. These counts do not establish boundaries for titles missing from the structured comparison or for future label revisions.

### Second review follow-up

The previous scan in `openfda_label/subsection.rs` used title words and numeric order without checking the word before the number or the whole interval that follows. A figure caption cost Savaysa 14.2 its last 828 characters. A skipped number let duloxetine 14.3 include 14.5. Removing unrelated decimal headings also moved the old end of dapagliflozin 14.1. Eliquis exposes a table value from a repeated source part without a printed chapter. Its repeated 14.1 title and Ozempic's lead to no usable alternative.

Check caption words, keep old limits separately from selectable numbers, and decline an uncertain end. Offer the whole section when no unique heading works. Check the recorded drug cases and compare both ends of every newly opened study with DailyMed on the original 2,000 labels and 480 further labels.

The words before the numbers include Figure, Study, Studies, Trial and Table, sometimes after another Figure. A sentence ending in “study.” is different. The chapter title itself can repeat before 14.1 in estradiol. Keep the chapter title, exclude captions and other chapter numbers from selection and listing, and keep the original stops separately. A possible higher number inside a newly selected part makes its end uncertain. This includes Victoza 14.2 and Retevmo 14.4. Both now offer the whole chapter. A repeated heading that cannot disambiguate the request also offers the whole chapter.

Against the same DailyMed revisions, none of the previously correct parts changed in the 2,000 or the additional 480. Every part opened by a new heading matched at both ends (900 and 770 respectively). Six of those comparisons used inline paragraphs or content instead of structured titles. The stricter rules cost 101 of the 1,580 earlier gains in the original review. Of the 101, 22 are now unclear, 68 stop early and 11 run long at established boundaries. The additional 480 lost 73 gains and recovered Savaysa 14.2. The comparison covers locatable headings, not every possible numbering style.

The requested upper limit on established ends supersedes two original case expectations. It retains short stops at table values in Keytruda 14.8 and Xalkori 14.1, leaving 136 of 138 exact matches. Of the other 148 structured parts on 37 labels, 143 match. Xarelto, Farxiga and Imbruvica 14.1 stop early, and Eliquis and Ozempic 14.1 remain ambiguous. Other chapters retain 1,023 correct bounds out of 1,121.

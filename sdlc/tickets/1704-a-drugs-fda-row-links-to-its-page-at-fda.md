# 1704 — A Drugs@FDA row links to its page at FDA

Status: COMPLETE.
Landed: 0c0f3c12801a516ddf26ff6696916f4ff1c6571c

Milestone: 1.0.4

## Outcome

Every row of a Drugs@FDA search carries the link of its application's page at FDA.

## Why

A prompt that lists the new drugs of 2026 with "a link to its FDA page" works with 1.0.3, but no row has the link. The agent built all 60 from the application numbers. A link that an agent makes up by itself can be wrong, and nobody would see it.

## Change

- A row has the link of the application's overview page at FDA, made by the program from the application number, NDA, ANDA and BLA alike. It is there without being asked for, and `fields` can choose it.
- The application's own card and its approvals carry the same link, from one function. If they already have one, use that.
- A refusal of a column name names columns that work: in that run one error proposed `identity.url`, which then failed too.
- This is the first piece of 1690; the other answers follow there.

## Proof

- Ten rows from real replies, NDA and BLA: each link opened once shows the application it stands beside.
- `drug search` with `approved_from` 2026-01-01 and `fields` for name, company, date and link: accepted at the first try.
- Each FDA link adds 103 bytes including its JSON key. The ten-row January search with selected fields grew from 5,310 to 6,340 bytes (19.4%).

## Where this stands

Search rows now carry `identity.url` by default, including searches by name, applicant and original approval date. The Markdown table shows it too. Application cards use `header.url` and approvals use `identity.url`. All three use the existing `drugsfda::application_url`.
No field was removed, renamed or changed. The query text, other sources and submission document links are unchanged.
The recorded cases cover NDA, ANDA and BLA, the four selected fields, the card and approvals. The measured growth is accepted so each application carries a checkable link.

## Report

Before the change, approvals-by-date, sponsor-newest and approvals-brand each failed on a missing URL. After the change, those three and approvals-applicant passed. The typed search for WELGEMDA returned the name, sponsor, approval date and link. The refusal for `url` suggested the same working `identity.url` selection. Formatting and Clippy passed.

The live Drugs@FDA search for NDA and BLA approvals from 2026-01-01 accepted `name,original_submission.event.attribution.submitter,original_approval.date,identity.url` on the first call and returned 10 of 140. A source can omit the brand name. The first row was NDA218328 with a link to application 218328.

Manually checked FDA's overview headings against recorded rows from sponsor-newest and approvals-applicant. Ten matched in both type and number, including leading zeroes. They were NDA212526, BLA125504, BLA761349, NDA218436, NDA215358, NDA021560, NDA214012, NDA215833, NDA019500 and NDA210922. The browser could not open NDA050791, so it is excluded from the ten.

The existing URL plus its JSON key adds 103 bytes per row. The live selected reply was 6,340 bytes, including 1,030 bytes of links, or 19.4% growth over the same payload without links. The November 23–24 replay grew from 5,711 bytes on 1.0.3 to 6,123 bytes (7.2%). Removing just the four links left identical JSON. Markdown showed the FDA application column for all four rows.

In the sponsor searches only step 7 of sponsor-original-approval changed its byte limit, from 6,900 to 7,400. The four 2023 applications now take 7,254 bytes with their overview links. The adjacent 2024 search keeps its 6,900-byte limit. The landing check found one more: the compact approvals history of approval-document-fields takes 3,099 bytes with its link, so its limit goes from 3,000 to 3,200.

## Markdown review

The FDA link now counts separately from the eight data columns only when the search shows it. Other search tables keep their existing width. The review fix changes no JSON.

Before the fix the recorded NOVARTIS search with `--sort newest --limit 5 --fields original_approval.submission_number,latest_submission.submission_number --format md` omitted both requested columns. After the fix NDA212526 shows original submission 1 and latest submission 11 beside its FDA link. The same search without `--fields` shows all five application links.

All 28 selected cases passed, including approvals-by-date, approvals-brand, approvals-applicant, sponsor-newest, sponsor-original-approval and the Markdown searches. All eight renderer unit tests, workspace Clippy with warnings denied and workspace formatting passed.

The docs checker reads JSON-form cases as JSON. Moving the step 7 size explanation from a YAML comment to the case's `verified` field kept that case readable by both tools. The sponsor-original-approval replay and `make docs-check` then passed with the tracked files committed in the temporary checkout.

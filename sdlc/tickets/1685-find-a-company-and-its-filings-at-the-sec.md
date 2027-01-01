# 1685 — Find a company and its filings at the SEC

Status: OPEN.

Milestone: after 1.1
Reader: yes, because a wrong company's filings would read as the right one's.

## Outcome

A person can ask which company makes news about a drug or target: find a company by name or ticker, list its filings by kind and date, and find filings that mention a word, each with a link to the SEC.

## The source

- Reuse: "All Government-created content on sec.gov and EDGAR public filing content are free to access and reuse" (<https://www.sec.gov/about/webmaster-frequently-asked-questions>). Name the SEC as the source.
- Limit: "limit users to a total of no more than 10 requests per second, regardless of the number of machines" (<https://www.sec.gov/privacy>). Above it, an address is held back until its rate has been below the limit for 10 minutes.
- They ask for a declared User-Agent with a name and an email address. There is no key.
- Companies and tickers: `company_tickers.json`. The SEC does "not guarantee accuracy or scope".
- Filings of one company: `data.sec.gov/submissions`, documented.
- Words in filings: `efts.sec.gov/LATEST/search-index` answers without a key, but **no SEC page read on December 28, 2026, documents it**. It is what the SEC's own search page asks. It can change without notice.

## Change

- **Packed:** a small table of company, ticker and CIK, renewed like our other packed sources. It works without a contact.
- **Asked live:** filings by company, kind (8-K, 10-K, 10-Q) and date, and filings by words. Company, ticker, kind, date, title and link. No text of a filing is summarised.
- **The contact:** a person sets their own name and email address, the way BioMCP takes a source key today. Without it, live filings are off, and the answer says so in one line with the setting's name. The contact goes to nobody but the SEC and is never logged, printed in an answer or put into the request cache. The hosted server has its own, from its configuration.
- **One brake** for all requests to the SEC from one process, with the hosted share as for the other sources, and saved replies.
- If the word search changes its form, the answer says that this part is unavailable; the documented parts keep working.

## Not in this ticket

Reading filings, financial figures (XBRL), alerts, other countries.

## Proof

- Recorded replies: a company by name, by ticker and one that isn't there; filings by kind and date; a word search with several pages, and one with no hit; a refusal for too many requests.
- Without a contact no request leaves for the SEC, and the table still answers.
- The contact appears in no log, answer, cache or recorded reply. Planted, the check finds it.
- The brake holds when several calls come at once.

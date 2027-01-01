# What is 1.1 for?

**Answer:** Finding the drugs against a target and how far each is in trials, and searches that count and find the right records. 1.1 holds:

- the drugs that the NCI Thesaurus ties to a target, and a drug found there by its code name;
- the drugs in the trials of a target, and the trial stage of up to 20 drugs in one call;
- the new drugs FDA approved in a period, counted as FDA counts them;
- products of two or more drugs, however they are written;
- a gene search for trials that doesn't match a site's city, and genes given by number;
- replies that say first what they leave out.

The [change notes](../../CHANGELOG.md) list everything. Tickets with `Milestone: 1.1` are what is still to come before the release.

**Later, in no version yet:** datasets, documents, and saved work kept in the cloud for each hosted account, in one SQLite file per account. Saved searches, lists and notes on a person's own computer shipped in 1.0. The order follows what measurement shows helps, against the last release. Saved record formats belong to BioMCP, not BioData. New sources come from [the running list](../planning/sources-to-add.md) once Ian has weighed what an evaluation shows is missing.

[A 1.0.x release makes no breaking change on purpose](does-biomcp-keep-old-names-and-formats-working.md). 1.1 removes no command, option or JSON field either. Its change notes say what answers differently and what to check in a program. One breaking change waited for 1.1 and is in it:

- A leading "c" is [no longer dropped to find a gene](does-biomcp-guess-meaning-from-text.md). COS opened MID1 that way and is now not found. A name counts when HGNC lists it, hyphens and spaces aside, as c-Myc for cMYC, or when UniProt does, or when the NCI Thesaurus gives it to the gene and it is one letter in front of the gene's symbol, as cMET, or of an alias that is the gene's alone. HGNC's approved names, such as insulin, count too. Any other name of NCI's only offers the gene, as TNNT2 for cTNT.

The website isn't part of any version. It changes on its own.

**Why:** Ian put datasets in 1.1 on November 11, 2026, and separated the website from versions on December 21. On the order: "BioMCP has got to be more efficient and effective, or else it's not worth the time." On state, he named "using S3 buckets or SQLite for managing data". On sources, November 5, 2026: an evaluation comes first, then he decides. On breaking changes, December 21, 2026: "that's what 1.1 will be for." The 1.1 tickets of December 28 to 31, 2026 come from measured questions, such as which drugs act on KRAS, and none of them builds datasets, documents or cloud storage.

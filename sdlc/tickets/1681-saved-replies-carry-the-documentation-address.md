# 1681 — Saved replies carry the documentation address

Status: COMPLETE.
Landed: 863a0fc7485022f2bf13dfc5fdbdd961c5c10654

## Outcome

A saved reply never holds a caller's internet address. The recorder writes the documentation address in its place, every saved reply follows that, and a check refuses one that doesn't.

## Why

Some services repeat the caller's address in a reply. NCBI does it when it refuses too many requests: `{"error":"API rate limit exceeded","api-key":"<address>","count":"4","limit":"3"}`. A recording should keep the shape of that reply and not who asked. `tests/replies/gene/clinvar-throttled` already uses the documentation address `2001:db8::1`; the recorder and the other replies should do the same.

## Change

- **The recorder** (`crates/biomcp-fetch/src/record.rs`): before a reply is written, an address in it that is public becomes `2001:db8::1`, or `192.0.2.1` for IPv4. Two rules decide what counts as an address:
  - An IPv6 address counts wherever it stands. Read it as an address, not as a pattern: a time, a range or a Rust path is not one.
  - An IPv4 address counts only when it is the whole value of a field that names a caller, such as `api-key`, `ip`, `client_ip`, `remote_addr` or `x-forwarded-for`. Enzyme numbers such as `3.4.21.4`, section numbers and version numbers look the same and must stay as they are.
  - What isn't text stays byte for byte. If a binary reply holds a caller's address as text, the capture fails instead of being changed.
  - What the caller of the recorder gets back in that run is the live reply, unchanged. Only the file differs.
  - Private, loopback, link-local and documentation addresses stay. `destination.rs` already knows which addresses are public; use it, not a second list.
- **The saved replies** under `tests/replies` that carry an address in NCBI's refusal get `2001:db8::1`. Nothing else in those files changes: not the order, the spacing or the other fields.
- **The check** (`crates/biomcp/tests/ratchets`): every file under `tests/replies` and `tests/fixtures` is held to the same two rules. It names the file and the line and never prints the address. One owner holds the rules, for the recorder and the check alike.

## Not in this ticket

Any change to what BioMCP answers, to the replay format, or to files outside the recorder, the saved replies and the checks. No new dependency.

## Proof

- After review, three recording tests failed on the stored body and the planted check missed nine locations. Both now cover caller names across case, hyphens and underscores, the two additional proxy headers, IPv6 touching a field colon or prose colon, escaped tabs and quotes in nested JSON. The tests compare the full live reply and exact stored body, including unrelated values.
- Passed 32 recorder tests, all 60 ratchets including their proofs, nine YAML replays, help examples, the LitVar adapter replay, `cargo fmt --all --check` and Clippy for both changed crates with all targets and warnings denied. The saved-file check took 1.05 and 1.06 seconds and found no further matches.

- A recording of a refusal that repeats an IPv6 address, and one with an IPv4 address, is saved with the documentation address, and the run itself still sees the live reply. Red before the change.
- A planted saved reply with a public address fails the check, for IPv6 and for IPv4 in a caller's field; the message holds the file and the line but not the address. The planted address is a made-up public one, put together in the test.
- Enzyme numbers, HGNC's rows, section numbers, times and private or documentation addresses pass unchanged.
- The existing replay cases that read the changed files pass as before.

## Where this stands

The recorder will replace public caller addresses in saved text and refuse binary captures containing them, while the live reply stays unchanged.
Remove the caller values from 28 PubMed refusals and keep every other byte.
Recorder tests, planted ratchet violations, the full saved corpus and affected replay cases will prove it.

The original record.rs:243 keeps the whole text without checking it. Bundle text at line 235 does the same. HTTP bytes and RPC messages share record_sidecar.rs:101. The existing checks cover source terms but miss addresses. Use a recorder helper exported through lib.rs for the ratchet, expose destination.rs's predicate within the crate, guard sidecar publication and extend the recorder tests. Cover IPv6 in free text, IPv4 in caller fields, and nearby scientific numbers, times, paths and nonpublic addresses.

## Report

Done. The recorder checks the serialized copy at publication so the live response and in-memory bundle stay unchanged. The sidecar writer refuses a matching binary before writing it. The ratchet uses the same scanner for every file in both trees. It reports the first affected line per file. Caller fields include X-Real-IP and CF-Connecting-IP as well as the five examples above. Case, hyphens and underscores do not affect matching.

Before the fix both refusal recordings kept the caller value, the binary capture succeeded and the planted check missed the file and line. A further recording showed that escaping text line breaks could hide both families. All these cases pass now. The first planted tree also triggered an unrelated recording inventory rule, so the proof now exercises the address check directly.

Of 29 matching refusals, one already held the documentation value. All 29 now do. Comparing each original and final file with that value removed showed no other byte changes. The check found no other file. Two direct runs of the compiled check took 0.95 and 0.96 seconds. Wall time varied under load.

All 29 focused recorder tests and 60 ratchets including their proofs passed, as did the nine selected article and same-question cases, help examples and the LitVar adapter replay. Formatting and Clippy passed for the affected code. No outstanding implementation work or ticket discrepancy.

## Where this stands after review

Done. The same rule covers capture and file checks. The original 28 repairs remain unchanged. The quoted-key shortcut accepts trailing separators and escaped quotes.

Match caller names across case and separator spellings, including proxy headers, and handle adjacent IPv6 punctuation, escaped tabs and nested quotes.
Remove the fixed spelling and quote-depth assumptions in record_addresses.rs and keep the existing 28 repairs intact.
Prove each form through the recorder and planted files, comparing live and stored bytes, then repeat the focused checks and time the corpus scan.

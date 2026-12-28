# 1681 — Saved replies carry the documentation address

Status: OPEN.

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

- A recording of a refusal that repeats an IPv6 address, and one with an IPv4 address, is saved with the documentation address, and the run itself still sees the live reply. Red before the change.
- A planted saved reply with a public address fails the check, for IPv6 and for IPv4 in a caller's field; the message holds the file and the line but not the address. The planted address is a made-up public one, put together in the test.
- Enzyme numbers, HGNC's rows, section numbers, times and private or documentation addresses pass unchanged.
- The existing replay cases that read the changed files pass as before.

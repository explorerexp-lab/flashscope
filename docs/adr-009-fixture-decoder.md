# ADR 009 · Fixture decoder

Proposed for FS-003. Keep JSON dependencies outside the core. Use [serde](https://github.com/serde-rs/serde) 1.0.230 with derive and [serde_json](https://github.com/serde-rs/json) 1.0.157 on all three host targets. Cargo.lock pins registry versions and checksums.

Deserialize directly into a private struct with unknown fields denied. A generic JSON object can discard duplicate keys before validation. A handwritten parser would add escape, number and UTF-8 handling. Require an object explicitly because struct decoding can accept positional arrays. Require both nullable keys even when their values are null. Validate the source before importing the verdict.

Cargo metadata declares MIT OR Apache-2.0 for both direct libraries. For release review include serde_core, serde_derive, syn, proc-macro2, quote and itoa under the same choice, memchr under Unlicense OR MIT, zmij under MIT and unicode-ident under (MIT OR Apache-2.0) AND Unicode-3.0. Preserve applicable notices and check actual distributed components before release. No new external executable or device privileges.

Regression coverage includes escaped duplicates, missing nullable fields, arrays, noncanonical counts, truncation, source substitution and verdict conflicts. Re-run the differential corpus on decoder upgrades.

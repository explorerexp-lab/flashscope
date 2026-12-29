# Validation and release gates

## Test layers

1. Run `python3 scripts/check.py` to verify links, ticket references and the synthetic summary corpus. It uses explicit checks for the schema subset and cross-field invariants. It is not a general JSON Schema validator.
2. Unit-test the Rust reducer and state machine with deterministic time. Test monotonic accounting, overflow and event ordering. Make each fixture a golden case.
3. Replay sanitised engine outputs offline, grouped by OS, exact engine version, locale and expected parser outcome. Preserve malformed and truncated cases. No executables required.
4. Exercise CLI and desktop against identical fixture events. Compare the final summary objects and reasons.
5. Use an isolated virtual lab only after simulator review. Linux [dm-flakey](https://origin.kernel.org/doc/html/v6.19/admin-guide/device-mapper/dm-flakey.html), [dm-delay](https://docs.kernel.org/6.19/admin-guide/device-mapper/delay.html) and [dm-dust](https://docs.kernel.org/admin-guide/device-mapper/dm-dust.html) can model dropped writes, delays and bad blocks. Keep privileged jobs out of public PR runners.
6. Conduct operator-controlled hardware validation only under the [safety policy](safety.md).

## Mandatory regression matrix

| Case | Inject | Expected |
|---|---|---|
| T01 | 8 MiB backing store advertised as 32 MiB, modulo writes | Detect alias after all writes. No exact NAND claim |
| T02 | One wrong byte followed by cancellation | Unsafe survives interruption |
| T03 | Missing last file or terminal event | Incomplete |
| T04 | Reader remains, medium changes | Old session invalid |
| T05 | Same serial on two devices | No automatic history merge |
| T06 | Protected sibling or unknown extent | S2 denied |
| T07 | Output directory replaced or mount removed | No write or cleanup on replacement |
| T08 | Tool unavailable, invalid JSON or unknown version | Explicit reason, no pass |
| T09 | Prior SMART warning plus open failure | Preserve both flags |
| T10 | OS ignores desired cache mode | Label unsupported or separate run |
| T11 | Crash between intent and completion | Interrupted after restart, no writes resumed |
| T12 | Loss of permission or exhausted storage | Stop, preserve partial counters |
| T13 | Malicious device name containing markup and control characters | Escape locally and omit from export |
| T14 | Edited manifest, traversal or missing chunk | Reject unsafe input, never delete or regenerate |
| T15 | Clock rollback or long I/O stall | Monotonic elapsed time, cancellation remains draining |
| T16 | Cached versus direct result | Exclude from trend with reason |
| T17 | Differential replay of same job | CLI and UI agree byte for byte on summary fields |
| T18 | New schema or database migration failure | Preserve original data, refuse unsupported writes |

## Hardware evidence template

Record date, operator role, build hash, OS version, architecture, engine digest, physical connection, anonymised model, firmware if available, filesystem, expected capability, safety class, approved scope, observed result, discrepancies and reviewer. Separate capability rows by OS, engine and transport. Status values are untested, simulated, observed, reproduced and blocked. All rows initially untested on real hardware.

Target Apple Silicon macOS, Windows x64 and Ubuntu x64 first. Include USB 2 and 3 media, an SD reader, external SATA bridge and NVMe enclosure. Add Intel Mac and Linux ARM after access is confirmed. Do not generalise one bridge's behaviour to a model family.

## Release criteria

- **M0** passes offline CI, all summary and refusal fixtures, and unknown-input rejection. No device or helper code required.
- **Read-only preview** requires independent review of topology and parser semantics, redacted exports and hardware evidence for every advertised combination.
- **Write preview** additionally requires T01–T18 as applicable, explicit justification for omissions, interrupted I/O and replacement tests, and a second reviewer for each enabled path. Zero unresolved wrong-target access, data-loss defects or false passes.
- **Stable** requires signed artifacts, hashes, SBOM, source and notice compliance, tested installer removal and upgrades, recovery guidance, known issues, accessible UI and a verified private reporting channel. Publish exact exclusions. Never mark a blocked combination supported.

For incidents follow [SECURITY.md](../SECURITY.md). Preserve failing fixtures and revoke affected builds before repeating release checks.

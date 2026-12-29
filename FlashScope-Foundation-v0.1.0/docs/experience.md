# CLI and desktop behaviour

## First executable target

The following commands are acceptance examples for FS-004. They become available after implementation.

```sh
cargo run --locked -p flashscope-cli -- demo unknown --json
cargo run --locked -p flashscope-cli -- demo partial
cargo run --locked -p flashscope-cli -- demo corruption --json
```

Accept only embedded case names matching the [fixture filenames](../fixtures) without extensions. Never interpret a name as a file, URL or device. Decode, validate and independently recompute the verdict. The default terminal output starts with “SIMULATION”, then the conclusion, counts, findings and limits. JSON prints one v1 summary object plus newline to stdout. Diagnostics go to stderr. Non-interactive commands never prompt for writes.

| Exit | Meaning |
|---|---|
| 0 | Completed inspection with unknown health or passed_scope |
| 2 | Invalid request or malformed input |
| 3 | Refused by policy or unsupported |
| 4 | Incomplete, interrupted or failed |
| 5 | Attention or unsafe |

Prioritise invalid input, then confirmed adverse evidence, then refusal, then incomplete. Do not forward an engine's exit status unchanged.

## Future commands

`list` shows attachment sessions and topology. `inspect` explains capability gaps. `plan` previews one test. `run` revalidates the plan and acquires fresh consent. `report` exports redacted findings. `history` explains comparison exclusions. `retention check` validates a selected manifest. These names reserve design space only. Do not provide an unattended write switch in v1.

## Desktop wireframes in reading order

| View | Main content | Primary action | Exceptional state |
|---|---|---|---|
| Devices | Physical parents, children, connection and capacity | Inspect selected target | No media or mapping unknown |
| Overview | Strongest finding, evidence, missing data | Choose a diagnostic | Preservation advice replaces stress tests |
| Test preview | Scope, estimated time range, budget and risk | Cancel or confirm precise operation | Blocked reason and safer alternative |
| Running | Stage, measured bytes, elapsed time, errors | Stop safely | Draining with unresolved I/O |
| Results | Verdict, tested fraction, findings and next step | Export redacted summary | Interrupted results retain errors |
| History | Comparable sessions and exclusions | Compare or delete | Identity conflict requires manual resolution |

Standard view uses plain language. Expert details expand units, coordinates, versions, method, source and uncertainty. No separate verdict calculation in the UI. Never preselect a destructive target on hotplug. Use text and icons alongside colour. Provide keyboard focus order, screen-reader status, reduced motion, light/dark themes and a tabular alternative to charts.

## Sample result copy

**Verification incomplete.** 512 MiB matched the reference before disconnection. The remaining 512 MiB of this test was not checked. Reconnect and review identity before starting another test.

**Data mismatch.** At least one byte differed from the reference. Keep independent copies and avoid further writes while deciding whether to recover data.

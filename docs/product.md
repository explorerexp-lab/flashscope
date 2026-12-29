# Product requirements

## People and decisions

| User | Decision | Evidence to present |
|---|---|---|
| Owner of an old pendrive | Reuse or retire? | Verified range, errors, interval and unknown wear |
| Buyer of new media | Does it hold the advertised data? | Reported bytes, tested payload, alias evidence, gaps |
| Photographer | Can it sustain a recording workload? | Time below requested rate, stalls, test length and conditions |
| Developer using an external SSD | Why is it slow? | Link, workload, cache policy, temperature and matched baseline |
| Technician | Which device failed and what changed? | Redacted report, reproducible test recipe, history confidence |

## V1 requirements

| ID | Required behaviour | Acceptance example |
|---|---|---|
| P01 | Discover topology and explain capability gaps | A reader without media shows no testable target |
| P02 | Read supported hardware evidence | Access denied and absent telemetry have distinct messages |
| P03 | Verify available space on eligible expendable media | 3 GiB verified on a 64 GB volume stays a 3 GiB result |
| P04 | Produce reproducible performance measurements | Cached runs never enter a direct-I/O baseline |
| P05 | Distinguish readability from verified content | A successful scan without a reference proves accessibility only |
| P06 | Preserve history locally with opt-in linking | Two identical serials stay separate pending resolution |
| P07 | Verify retained data against a prior manifest | A missing manifest yields incomplete evidence |
| P08 | Explain actionable findings | Verified corruption overrides an otherwise favourable benchmark |
| P09 | Provide CLI and keyboard-accessible desktop parity | Both render the same finding codes and coverage |
| P10 | Keep exports private by default | No path, label, serial or raw tool output appears in shared JSON |

## User journeys

**Unknown USB stick.** Inspect without writing. Explain missing telemetry. Ask whether anything needs preserving before offering verification. Show the selected volume under its physical parent, expected bytes, possible loss and cancellation effects. After verification, offer a portable report and an optional retention baseline.

**Failing disk.** Show recorded read failures first. Pause additional stress tests. Offer preservation guidance and report export. Do not suggest formatting as recovery.

**Returning user.** Match identity conservatively, show comparable history, explain why unrelated runs are excluded and allow local history deletion.

## Scope boundary

Target USB sticks, removable cards, external HDDs and SSDs first. Inspect internal disks only under the later read-only policy. Composite disks, encrypted mappings, virtual disks and network mounts are inspection-only when understood, otherwise unsupported. No raw writes, repair, cloning, partitions, sanitisation, firmware changes, endurance loops, unattended writes or remote agents in v1. No guaranteed lifespan, brand certification or universal speed thresholds.

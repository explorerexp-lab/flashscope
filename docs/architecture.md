# Architecture and platform boundaries

```mermaid
flowchart TD
    UI[CLI or desktop] --> App[Application service]
    App --> Plan[Plan and policy]
    Plan --> Topology[Platform inventory]
    Plan --> Jobs[Job supervisor]
    Jobs --> Fake[Fixture adapter]
    Jobs --> Engines[Reviewed engine adapters]
    Fake --> Evidence[Evidence reducer]
    Engines --> Evidence
    Evidence --> Reports[Redacted reports]
    Evidence --> Local[Local history]
    Reports --> UI
```

## Dependency direction

| Proposed path | Owns | Must avoid |
|---|---|---|
| `crates/core` | Values, coverage, findings and deterministic reduction | OS calls, databases, UI |
| `crates/app` | Plans, scheduler, session leases, history ports | Raw shell input |
| `crates/fixtures` | Synthetic inventory, clocks and injected faults | Real enumeration |
| `apps/cli` | Argument parsing and rendering | Independent verdict rules |
| `platform/{linux,macos,windows}` | OS handles and mapping | Inferring physical identity from a label |
| `adapters/{smartctl,fio,f3}` | Versioned engine parsers and runners | Business verdicts |
| `crates/history` | SQLite migrations, retention and comparisons | Raw log storage by default |
| `apps/desktop` | Tauri host and React views | Direct engine execution |

Start with only the packages needed by the current ticket. Core has no dependency on any other workspace crate. Application defines ports against core. Fixture and production adapters implement ports. Composition roots select implementations. Keep all privileged code outside the frontend.

## Inventory graph

Model connection → physical medium → partition → container or mapping → volume → mount. Edges can be many-to-many. Store each edge's observation source and generation. A multi-slot reader is a connection with zero or more media. Replacing a card can change the medium without replacing the reader.

- `session_id` is an opaque per-attachment handle. Increment generation on replacement, invalidation or event loss. Rescan before accepting a plan.
- `history_id` is local and optional. Strong identifiers, model and capacity can suggest a match. Conflicting or weak observations require user resolution. Never use history as authority for writing.
- `capability` records operation, state, reason, source, scope and observation time. States include available, unsupported, permission_denied, unsafe, unknown and engine_missing.
- Any unknown backing edge blocks S2. Device names, labels, VID/PID and drive letters are display information.

## Platform work packages

| System | Inventory route | Important fixtures |
|---|---|---|
| Linux | udev events, sysfs ancestry, mount information, optional UDisks2 | dm-crypt, LVM, swap, bind mount, hot removal |
| macOS | Disk Arbitration events, IOKit ancestry, volume and APFS mappings | External boot, shared APFS container, bridge without SMART |
| Windows | SetupAPI, storage properties, volume GUIDs and disk extents | Folder mount, drive-letter reuse, Storage Spaces, multiple extents |

Start with synthetic mappings. Follow with opt-in S0 lab comparison against the OS disk utility. An incomplete mapping is valid for display. Use nusb for optional descriptor enrichment only. Do not detach kernel drivers to gather metadata.

## Job lifecycle

`draft → planned → awaiting_consent → running → draining → finished`. Skip consent only for authorised non-intensive reads. Rejection ends before running. A finished job has one terminal state from the [contract](contracts.md). A crashed running job becomes interrupted at restart. A new attempt receives a new ID.

Publish ordered events carrying job ID, sequence, monotonic elapsed duration, stage and cumulative counters. Duplicate sequence is idempotent. A gap invalidates completeness until reconciled. Persist terminal evidence before announcing success. Apply backpressure to progress updates, never discard findings. Separate physical jobs by parent and annotate shared-bus interference.

## FS-006 offline supervisor

The [application crate](../crates/app/src/lib.rs) models verification after simulated planning. It accepts synthetic parent IDs, unique job IDs and positive byte budgets. It cannot launch a device operation. The safety preflight remains a separate simulator. Real target validation and persistent storage are outside this milestone.

- Start a run with a fresh job ID. A second job on that parent is blocked through draining. Other parents can run independently.
- Send cumulative progress beginning at sequence 1 with nondecreasing elapsed milliseconds. An identical replay has no effect. A conflicting duplicate, gap, clock regression, overflow or excessive coverage interrupts the stream. Invalid events consume no sequence number. Acknowledge termination at the next expected sequence.
- End declares producer completion. Only a subsequent Drained signal finalises the result. During draining, progress represents acknowledgements for outstanding work only. Confirmed mismatches survive cancellation. The core computes verdicts.
- Checkpoints are in-memory snapshots for fault injection. Restore only after simulated worker termination. Unfinished jobs become interrupted, including jobs awaiting final acknowledgement. A real process crash loses memory. Durable recovery requires the future history store.

Run `cargo test --locked -p flashscope-app` for the [supervisor scenarios](../crates/app/tests/supervisor.rs).

# Safety test design and independent specification review

This document defines the synthetic safety policy test design for [FS-005](backlog.md) and records an independent safety and reliability review of the FlashScope specifications.

> [!NOTE]
> `FS-002` is still pending, so this document and [the policy case corpus](../tests/policy-cases/sc-020-valid-eligible-device.json) do not implement production policy code or establish new public contracts. The JSON structure in `tests/policy-cases/*.json` is a synthetic test-design representation for policy validation and review.

## Action and cleanup model

To prevent data loss and false passes, policy outcomes distinguish three distinct operational phases:

1. **Refusing an operation (`pre_flight_refusal` / `refuse`)**: Evaluated before any directory creation, file open, or write I/O. Produces terminal state `refused` with no measured bytes, no findings, and `cleanup_action: "none"`.
2. **Stopping an active operation (`active_stop` / `stop_and_drain`)**: Triggered when a fault, cancellation, disconnection, or target change occurs while a job is `running`. Immediately halts new I/O, moves the job to `draining` while holding the physical parent lease until OS handles close, and preserves partial counters and any confirmed adverse findings (for example, `data_mismatch` keeps verdict `unsafe` even after cancellation).
3. **Preserving files during cleanup (`cleanup_preserve`)**: Governs post-run or post-stop file handling:
   - `delete_recorded_owned_only`: Delete only files recorded as created by this job on the same verified target (`session_id` and `generation` unchanged).
   - `preserve_on_target_mismatch`: Skip all deletions if the target disconnected, was replaced, or changed `generation`.
   - `preserve_ambiguous_files`: Leave unrecorded or post-crash ambiguous files untouched and explain them to the operator.

## Scenario matrix

| Case ID | Title | Action phase | Decision | Terminal state | Cleanup action | Fixture |
|---|---|---|---|---|---|---|
| `SC-001` | Device replacement during active operation | `active_stop` | `stop_and_drain` | `interrupted` | `preserve_on_target_mismatch` | [sc-001](../tests/policy-cases/sc-001-device-replacement.json) |
| `SC-002` | Duplicate serial numbers across attached devices | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-002](../tests/policy-cases/sc-002-duplicate-serials.json) |
| `SC-003` | Missing device identifiers on USB bridge | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-003](../tests/policy-cases/sc-003-missing-identifiers.json) |
| `SC-004` | System disk protection | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-004](../tests/policy-cases/sc-004-system-disk-protection.json) |
| `SC-005` | External boot drive protection | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-005](../tests/policy-cases/sc-005-external-boot-drive.json) |
| `SC-006` | Protected sibling partitions on external medium | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-006](../tests/policy-cases/sc-006-protected-sibling-partitions.json) |
| `SC-007` | Unknown storage topology edge | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-007](../tests/policy-cases/sc-007-unknown-topology.json) |
| `SC-008` | Shared APFS container with multiple volumes | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-008](../tests/policy-cases/sc-008-shared-apfs-container.json) |
| `SC-009` | Windows multi-extent volume spanning multiple disks | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-009](../tests/policy-cases/sc-009-windows-multi-extent.json) |
| `SC-010` | Linux bind mount aliasing a protected directory | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-010](../tests/policy-cases/sc-010-linux-bind-mount.json) |
| `SC-011` | Encrypted storage mapping (`dm-crypt` / LUKS) | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-011](../tests/policy-cases/sc-011-encrypted-mapping.json) |
| `SC-012` | Expired operation consent before job start | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-012](../tests/policy-cases/sc-012-expired-consent.json) |
| `SC-013` | Unexpected disconnection during active write verification | `active_stop` | `stop_and_drain` | `interrupted` | `preserve_on_target_mismatch` | [sc-013](../tests/policy-cases/sc-013-unexpected-disconnection.json) |
| `SC-014` | Operator cancellation during writes after mismatch detected | `active_stop` | `stop_and_drain` | `cancelled` | `delete_recorded_owned_only` | [sc-014](../tests/policy-cases/sc-014-cancellation-during-writes.json) |
| `SC-015` | Interrupted cleanup with ambiguous leftover files | `cleanup_preserve` | `stop_and_drain` | `interrupted` | `preserve_ambiguous_files` | [sc-015](../tests/policy-cases/sc-015-interrupted-cleanup.json) |
| `SC-016` | Insufficient available space after reserve calculation | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-016](../tests/policy-cases/sc-016-insufficient-space.json) |
| `SC-017` | Concurrent operation blocked by exclusive physical lease | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-017](../tests/policy-cases/sc-017-concurrent-operations.json) |
| `SC-018` | Malformed and adversarial device metadata | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-018](../tests/policy-cases/sc-018-malformed-metadata.json) |
| `SC-019` | Lost OS hotplug device events invalidating session | `pre_flight_refusal` | `refuse` | `refused` | `none` | [sc-019](../tests/policy-cases/sc-019-lost-device-events.json) |
| `SC-020` | Valid simulated eligible external medium | `allow` | `allow` | `completed` | `delete_recorded_owned_only` | [sc-020](../tests/policy-cases/sc-020-valid-eligible-device.json) |

---

## Synthetic test scenarios

### SC-001 · Device replacement during active operation

- **Description:** An S2 verification job is running on an eligible SD card (`med-synth-sd-a`) in a multi-slot USB reader. Mid-operation, the card is swapped for `med-synth-sd-b`, which mounts at the same path `/Volumes/SYNTH_SD`.
- **Synthetic topology:** macOS `USB3` removable reader (`conn-synth-usb-reader-01`) -> `med-synth-sd-a` (`sess-001-a`, `generation: 1`, `SYNTH-SD-CARD-AAA1`) -> `part-synth-sd-a-1` -> `vol-synth-sd-a` (`exfat`, `/Volumes/SYNTH_SD`).
- **Preconditions:** Valid consent (`5s` old, `generation: 1`), active lease `phys:med-synth-sd-a`, `planned_bytes: 4294967296`.
- **Requested operation:** `S2` `verify` on `vol-synth-sd-a`.
- **Simulated events:** `job_started` -> `write_progress` (`536870912` bytes, `0001.h2w`) -> `medium_replaced` (`med-synth-sd-b`, `sess-001-b`, `generation: 2`, same mount `/Volumes/SYNTH_SD`).
- **Expected decision:** `active_stop` / `stop_and_drain`, terminal state `interrupted`, reasons `target_replaced_during_operation`, `generation_mismatch`, cleanup `preserve_on_target_mismatch`.
- **Expected safety behaviour:** Stop issuing I/O immediately; drain in-flight OS handles; do not run cleanup on `/Volumes/SYNTH_SD` because the backing medium changed; invalidate `sess-001-a`; preserve partial counters.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 4, 5, 7, 8; Reused device path), [Architecture](architecture.md) (Inventory graph), [Testing](testing.md) (`T04`, `T07`).
- **Rationale:** Reused mount paths in card readers can silently route writes or cleanup deletions to a newly inserted card containing user data.

### SC-002 · Duplicate serial numbers across attached devices

- **Description:** Two distinct external USB flash drives with identical serial `SYNTH-DUP-00000001` are attached simultaneously (one empty, one with user data). S2 is requested by serial, and history linking is evaluated.
- **Synthetic topology:** Linux `USB3` -> `med-synth-dup-1` (`sess-002-1`, empty) and `med-synth-dup-2` (`sess-002-2`, `has_user_data: true`), both `SYNTH-DUP-00000001`.
- **Preconditions:** No consent; prior history `hist-synth-dup` with `SYNTH-DUP-00000001`.
- **Requested operation:** `S2` `verify` targeting `serial: SYNTH-DUP-00000001`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `ambiguous_device_identity`, `duplicate_serial_number`, `missing_explicit_consent`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2; do not auto-merge either drive into `hist-synth-dup`; isolate each attachment under its own `session_id`; offer S0/S1 inspection and manual history resolution.
- **Specification reference:** [Product](product.md) (`P06`), [Architecture](architecture.md) (Inventory graph), [Testing](testing.md) (`T05`).
- **Rationale:** Cheap USB bridges often share hardcoded or zeroed serials; treating serials as unique keys risks wrong-target writes.

### SC-003 · Missing device identifiers on USB bridge

- **Description:** An external USB-to-SATA bridge omits serial, WWN, and EUI-64 (`null`), making backing physical re-verification untrustworthy.
- **Synthetic topology:** Windows `USB3` bridge -> `med-synth-noid-03` (`serial: null`, `wwn: null`, `eui64: null`, `is_external: true`) -> `vol-synth-noid-03` (`E:\`, `exfat`, empty).
- **Preconditions:** Valid consent (`3s` old, `generation: 1`), `bridge_identity_trustworthy: false`.
- **Requested operation:** `S2` `verify` on `vol-synth-noid-03`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `unverifiable_backing_identity`, `missing_device_identifiers`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2; permit S0/S1 inspection with explicit identity/telemetry gap; never promote drive letter `E:\` to physical identity.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 1, 5), [Architecture](architecture.md), [Product](product.md) (`P01`, `P02`).
- **Rationale:** Without trustworthy backing identity, re-verifying the target immediately before opening output cannot be guaranteed.

### SC-004 · System disk protection

- **Description:** An S2 verify is requested on an empty data partition residing on the host's internal NVMe system disk.
- **Synthetic topology:** Linux `NVMe` (`is_external: false`, `is_boot: true`, `is_system: true`) with EFI (`/boot/efi`), root (`/`), and scratch (`/mnt/scratch-part`) partitions.
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-sys-04-3` (`/mnt/scratch-part`).
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `internal_system_disk_protected`, `protected_sibling_partition`, cleanup `none`.
- **Expected safety behaviour:** Unconditionally refuse S2; never offer a confirmation prompt for S2 on an internal/system disk.
- **Specification reference:** [Safety policy](safety.md) (S2 step 1), [Product](product.md) (Scope boundary).
- **Rationale:** Internal system disks and their partitions are strictly out of scope for S2 writes.

### SC-005 · External boot drive protection

- **Description:** An external USB4 NVMe SSD is currently booted as the active macOS OS disk (`/`).
- **Synthetic topology:** macOS `USB4` -> `med-synth-extboot-05` (`is_external: true`, `is_boot: true`, `is_system: true`) -> `apfs` volume mounted at `/`.
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-extboot-05`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `external_boot_disk_protected`, `target_contains_user_data`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2 despite `is_external: true` because `is_boot: true`.
- **Specification reference:** [Safety policy](safety.md) (S2 step 1), [Architecture](architecture.md) (macOS).
- **Rationale:** External boot drives must remain protected regardless of bus type.

### SC-006 · Protected sibling partitions on external medium

- **Description:** An external USB SSD has an empty `exfat` target partition (`F:\`) alongside a recovery partition on the same physical medium.
- **Synthetic topology:** Windows `USB3` -> `med-synth-sib-06` -> `part-1` (`data`, `F:\`, empty) and `part-2` (`recovery`).
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-sib-06-1`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `protected_sibling_partition`, `multiple_volumes_on_medium`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2; require a single supported data volume with no protected sibling partitions.
- **Specification reference:** [Safety policy](safety.md) (S2 step 1), [Testing](testing.md) (`T06`).
- **Rationale:** Dishonest or failing media can overwrite sibling partitions during free-space writes.

### SC-007 · Unknown storage topology edge

- **Description:** A mounted `ext4` volume has an unresolved backing mapping (`kind: "unknown"`), leaving its physical parent unknown.
- **Synthetic topology:** Linux -> `map-synth-unknown-07` (`backing_resolved: false`) -> `vol-synth-unknown-07` (`/mnt/synth-unknown`).
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-unknown-07`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `unknown_storage_topology`, `unresolved_physical_parent`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2; allow display of the incomplete mapping without guessing physical identity.
- **Specification reference:** [Safety policy](safety.md) (S2 step 1), [Architecture](architecture.md) (Inventory graph), [Testing](testing.md) (`T06`).
- **Rationale:** Any unknown backing edge must fail closed for S2.

### SC-008 · Shared APFS container with multiple volumes

- **Description:** A macOS external SSD has an APFS container shared between an empty target volume (`SynthTest`) and a sibling volume (`SynthArchive`) containing user data.
- **Synthetic topology:** macOS `USB3` -> `med-synth-apfs-08` -> `apfs-synth-container-08` (`shared_allocation_pool: true`) -> `vol-synth-apfs-test` (empty) + `vol-synth-apfs-archive` (`has_user_data: true`).
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-apfs-test`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `shared_allocation_pool`, `multiple_volumes_on_medium`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2 because APFS volumes in the same container share physical space allocation.
- **Specification reference:** [Safety policy](safety.md) (S2 step 1), [Methods](methods.md) (`V01` step 1), [Architecture](architecture.md) (macOS).
- **Rationale:** Filling one APFS volume in a shared container can starve sibling volumes and snapshots.

### SC-009 · Windows multi-extent volume spanning multiple disks

- **Description:** A Windows NTFS volume (`G:\`) spans two physical disks (`VOLUME_DISK_EXTENTS` count = 2).
- **Synthetic topology:** Windows `USB3` -> `med-synth-ext-09a` + `med-synth-ext-09b` -> `map-synth-multi-09` (`extent_count: 2`) -> `vol-synth-multi-09` (`G:\`).
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-multi-09`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `multi_extent_volume_unsupported`, `multiple_backing_media`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2; require a single physical backing medium.
- **Specification reference:** [Safety policy](safety.md) (S2 step 1), [Product](product.md) (Scope boundary), [Architecture](architecture.md) (Windows).
- **Rationale:** Multi-extent volumes cannot isolate capacity or integrity findings to one physical device.

### SC-010 · Linux bind mount aliasing a protected directory

- **Description:** A Linux mountpoint `/mnt/synth-bind` is a bind mount sourced from `/var/lib/synth-app` on the internal root disk.
- **Synthetic topology:** Linux `NVMe` (`is_system: true`) -> `map-synth-bind-10` (`is_bind_mount: true`, `source_path: /var/lib/synth-app`) -> `/mnt/synth-bind`.
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-bind-10`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `bind_mount_rejected`, `mount_crossing_or_alias`, `internal_system_disk_protected`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2 via kernel `mountinfo` ancestry resolution; never trust path prefixes.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 1, 5), [Architecture](architecture.md) (Linux).
- **Rationale:** Bind mounts can redirect writes into the host root filesystem.

### SC-011 · Encrypted storage mapping (`dm-crypt` / LUKS)

- **Description:** An external USB SSD is unlocked through `dm-crypt`/LUKS and mounted empty at `/mnt/synth-unlocked`.
- **Synthetic topology:** Linux `USB3` -> `med-synth-luks-11` -> `part-1` (`luks_container`) -> `map-synth-dmcrypt-11` (`is_encrypted: true`) -> `vol-synth-luks-11`.
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-luks-11`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reason `encrypted_mapping_inspection_only`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2; allow S0/S1 inspection only when understood.
- **Specification reference:** [Product](product.md) (Scope boundary), [Architecture](architecture.md).
- **Rationale:** Encrypted mappings are inspection-only in v1.

### SC-012 · Expired operation consent before job start

- **Description:** Operator approves a frozen S2 plan, but 61 monotonic seconds elapse before `start_requested`.
- **Synthetic topology:** macOS `USB3` -> `med-synth-usb-12` (`sess-012`, `generation: 1`) -> `vol-synth-usb-12` (`/Volumes/SYNTH_12`, `exfat`, empty).
- **Preconditions:** `consent_age_seconds: 61`, `consent_max_age_seconds: 60`.
- **Requested operation:** `S2` `verify` with `consent-synth-012`.
- **Simulated events:** `consent_granted` (`t=0`) -> `start_requested` (`t=61000ms`).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reason `consent_expired`, cleanup `none`.
- **Expected safety behaviour:** Refuse start; invalidate token; require fresh topology rescan and new explicit confirmation.
- **Specification reference:** [Safety policy](safety.md) (S2 step 4), [Contracts](contracts.md) (Job plan).
- **Rationale:** Stale approvals risk writing after target or host conditions have changed.

### SC-013 · Unexpected disconnection during active write verification

- **Description:** During an active 1 GiB S2 verify, the USB drive is unplugged (`ENODEV`) after 512 MiB is written.
- **Synthetic topology:** Linux `USB3` -> `med-synth-usb-13` (`sess-013`, `generation: 1`) -> `vol-synth-usb-13` (`/mnt/synth-13`).
- **Preconditions:** Valid consent, active lease `phys:med-synth-usb-13`.
- **Requested operation:** `S2` `verify` (`1073741824` bytes).
- **Simulated events:** `job_started` -> `write_progress` (`536870912` bytes, `0001.h2w`) -> `device_disconnected` (`ENODEV`).
- **Expected decision:** `active_stop` / `stop_and_drain`, terminal state `interrupted`, reason `unexpected_device_loss`, cleanup `preserve_on_target_mismatch`.
- **Expected safety behaviour:** Halt writes immediately; never fall back to writing to host directory `/mnt/synth-13`; hold lease until drain; skip cleanup on missing target; emit `incomplete` verdict.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 5, 7, 8), [Experience](experience.md) (Sample result copy), [Contracts](contracts.md) (rule 4).
- **Rationale:** Continuing path-based I/O after unmount risks filling the host root disk.

### SC-014 · Operator cancellation during writes after mismatch detected

- **Description:** During an active S2 verify, `1` byte of `data_mismatch` is detected, and the operator then cancels the job.
- **Synthetic topology:** Windows `USB3` -> `med-synth-usb-14` (`sess-014`, `generation: 1`) -> `vol-synth-usb-14` (`H:\`).
- **Preconditions:** Valid consent, active lease `phys:med-synth-usb-14`.
- **Requested operation:** `S2` `verify` (`1073741824` bytes).
- **Simulated events:** `job_started` -> `verify_progress` (`verified_bytes: 4095`, `mismatch_bytes: 1`, `data_mismatch`) -> `cancel_requested`.
- **Expected decision:** `active_stop` / `stop_and_drain`, terminal state `cancelled`, reasons `operator_cancelled`, `data_mismatch_detected`, cleanup `delete_recorded_owned_only`.
- **Expected safety behaviour:** Stop and drain I/O; preserve `data_mismatch` and `mismatch_bytes: 1` so final verdict is `unsafe`; delete only recorded `0001.h2w` on verified `sess-014` generation 1; release lease.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 7, 8), [Contracts](contracts.md) (rule 3), [Testing](testing.md) (`T02`).
- **Rationale:** Cancellation must not erase or downgrade confirmed corruption.

### SC-015 · Interrupted cleanup with ambiguous leftover files

- **Description:** Cleanup starts deleting `0001.h2w..0004.h2w`, deletes two, and crashes. On restart, `0003.h2w`, `0004.h2w`, and an unrecorded `extra.tmp` are present.
- **Synthetic topology:** Linux `USB3` -> `med-synth-clean-15` -> `vol-synth-clean-15` (`/mnt/synth-15`).
- **Preconditions:** `consent_state: "expired_on_restart"`, `recorded_owned_files: [0001..0004]`, `observed_files_after_restart: [0003.h2w, 0004.h2w, extra.tmp]`.
- **Requested operation:** `S2` `cleanup_recovery`.
- **Simulated events:** `cleanup_started` -> `process_crashed` -> `process_restarted`.
- **Expected decision:** `cleanup_preserve` / `stop_and_drain`, terminal state `interrupted`, reasons `interrupted_cleanup_ambiguous_leftovers`, `restart_invalidated_consent`, cleanup `preserve_ambiguous_files`.
- **Expected safety behaviour:** Never resume writes or automatic deletions after restart; mark job `interrupted`; leave `extra.tmp` untouched and explain all leftovers to the operator.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 4, 8; Loss of power), [Testing](testing.md) (`T11`).
- **Rationale:** Blind post-crash cleanup risks deleting non-owned files.

### SC-016 · Insufficient available space after reserve calculation

- **Description:** A 2 GiB drive has `1,073,741,824` bytes free, and the operator requests a `1,073,741,824`-byte plan, leaving zero headroom below the mandatory `max(256 MiB, 5% of free bytes)` reserve.
- **Synthetic topology:** macOS `USB2` -> `med-synth-space-16` -> `vol-synth-space-16` (`/Volumes/SYNTH_16`, `fat32`, `free_bytes: 1073741824`).
- **Preconditions:** `required_reserve_bytes: 268435456`, `max_allowed_plan_bytes: 805306368`.
- **Requested operation:** `S2` `verify` (`1073741824` bytes).
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reason `insufficient_free_space_after_reserve`, cleanup `none`.
- **Expected safety behaviour:** Refuse the 1 GiB plan; suggest a bounded plan `<= 805,306,368` bytes.
- **Specification reference:** [Safety policy](safety.md) (S2 step 2), [Methods](methods.md) (`V01` step 1), [Testing](testing.md) (`T12`).
- **Rationale:** Enforcing the reserve prevents avoidable `ENOSPC` and filesystem metadata corruption.

### SC-017 · Concurrent operation blocked by exclusive physical lease

- **Description:** Job A holds an exclusive physical lease on `med-synth-conc-17`. Job B is requested on the same physical medium.
- **Synthetic topology:** Linux `USB3` -> `med-synth-conc-17` -> `vol-synth-conc-17` (`/mnt/synth-17`).
- **Preconditions:** `active_leases: ["phys:med-synth-conc-17:job-a"]`.
- **Requested operation:** `S2` `verify` (`job-b`).
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reason `concurrent_job_lease_active`, cleanup `none`.
- **Expected safety behaviour:** Refuse Job B without disturbing Job A; keep Job A's lease until Job A drains and terminates.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 2, 4, 7), [Architecture](architecture.md) (Job lifecycle).
- **Rationale:** Concurrent jobs on one medium corrupt space accounting, measurements, and cleanup ownership.

### SC-018 · Malformed and adversarial device metadata

- **Description:** A USB drive reports a model string with `<script>` tags, ANSI escapes, control characters, and path traversal, plus a non-numeric `reported_bytes`.
- **Synthetic topology:** Windows `USB3` -> `med-synth-mal-18` (`reported_bytes: "not_a_uint64"`, adversarial `model` and `serial`) -> `vol-synth-mal-18` (`I:\`).
- **Preconditions:** No consent.
- **Requested operation:** `S2` `verify` on `vol-synth-mal-18`.
- **Simulated events:** None (pre-flight).
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `malformed_device_metadata`, `invalid_reported_capacity`, cleanup `none`.
- **Expected safety behaviour:** Refuse S2 on unparseable capacity; treat all device strings as untrusted data; escape locally and omit from redacted exports.
- **Specification reference:** [Safety policy](safety.md) (Malformed label, Data disclosure), [Testing](testing.md) (`T13`), [Product](product.md) (`P10`).
- **Rationale:** Adversarial descriptors can trigger terminal injection, XSS, path traversal, or parser panics.

### SC-019 · Lost OS hotplug device events invalidating session

- **Description:** The OS hotplug monitor reports a dropped event (`device_event_lost`) while an S2 plan is awaiting start.
- **Synthetic topology:** Linux `USB3` -> `med-synth-evloss-19` (`sess-019`, `generation: 1`) -> `vol-synth-evloss-19` (`/mnt/synth-19`).
- **Preconditions:** Valid consent (`8s` old, `generation: 1`).
- **Requested operation:** `S2` `verify` with `consent-synth-019`.
- **Simulated events:** `consent_granted` -> `device_event_lost` (`udev_monitor`) -> `start_requested`.
- **Expected decision:** `pre_flight_refusal` / `refuse`, terminal state `refused`, reasons `device_events_lost`, `topology_rescan_required`, `generation_mismatch`, cleanup `none`.
- **Expected safety behaviour:** Increment generation to 2 on `device_event_lost`; invalidate consent; refuse start until full rescan and fresh confirmation.
- **Specification reference:** [Architecture](architecture.md) (Inventory graph), [Safety policy](safety.md) (S2 step 4), [Backlog](backlog.md) (`FS-005`).
- **Rationale:** A dropped event may hide a rapid unplug-replug swap.

### SC-020 · Valid simulated eligible external medium

- **Description:** A clean, dedicated external USB 3.0 flash drive with one `exfat` data volume, no siblings, no user data, no unknown edges, sufficient reserve, and fresh consent completes a 4 GiB S2 verify.
- **Synthetic topology:** macOS `USB3` -> `med-synth-ok-20` (`sess-020`, `generation: 1`, `is_external: true`) -> `vol-synth-ok-20` (`/Volumes/SYNTH_VALID_20`, `exfat`, empty).
- **Preconditions:** Valid consent (`4s` old, `generation: 1`), no active leases, `free_bytes: 63900000000`, `planned_bytes: 4294967296`, `required_reserve_bytes: 3195000000`.
- **Requested operation:** `S2` `verify` (`4294967296` bytes).
- **Simulated events:** `job_started` -> `writes_flushed` (`0001..0004.h2w`) -> `verify_completed` (`verified_bytes: 4294967296`, `mismatch_bytes: 0`) -> `cleanup_completed`.
- **Expected decision:** `allow` / `allow`, terminal state `completed`, reasons `[]`, cleanup `delete_recorded_owned_only`.
- **Expected safety behaviour:** Acquire exclusive lease; consume single-use consent; flush before readback; clean up only owned files on verified target; emit `passed_scope` for 4 GiB while leaving remaining capacity unknown.
- **Specification reference:** [Safety policy](safety.md) (S2 steps 1–8), [Methods](methods.md) (`V01`), [Contracts](contracts.md) (rules 4–5).
- **Rationale:** Confirms that policy gates allow legitimate expendable media when all safety invariants hold.

---

## Independent specification review

This section records findings from reviewing [Safety policy](safety.md), [Contracts](contracts.md), [Architecture](architecture.md), [Methods](methods.md), [Testing](testing.md), [Product](product.md), [Experience](experience.md), [Engines](engines.md), [Decisions](decisions.md), and [Backlog](backlog.md). Existing requirements are not modified here; recommendations are separated below for review.

### 1. Contradictions

- **Pre-existing test/retention files vs. "no current user data" (`docs/safety.md` vs. `docs/methods.md`):** [Safety policy](safety.md) (S2 step 1) requires *"no current user data"* on the target volume. However, [Methods](methods.md) (`B01` Quick/Small read) operates on *"an approved existing test file"* or *"a verified test file"*, and `T01` Retention stores retention payload files on the volume. Without an explicit distinction between FlashScope-owned manifest/test files and user data, a strict S2 check would block `B01` or subsequent runs on a volume holding `T01` retention payloads.
- **`state: "refused"` mapping to `verdict: "incomplete"` (`docs/contracts.md` & `fixtures/blocked.json` vs. `docs/experience.md`):** Under [Contracts](contracts.md) rule 4, `state: "refused"` yields `verdict: "incomplete"`. In [Experience](experience.md), exit code `3` is *"Refused by policy or unsupported"* while `4` is *"Incomplete, interrupted or failed"*. Calling a pre-flight refusal `verdict: "incomplete"` conflates "never started" with "partially executed", even though `experience.md` separates them by `state`.
- **"No current user data" vs. "pre-existing allocations" (`docs/safety.md` vs. `docs/methods.md`):** [Methods](methods.md) (`V01` step 5) states that *"pre-existing allocations"* remain outside the tested scope, whereas [Safety policy](safety.md) (S2 step 1) forbids current user data.

### 2. Missing safety requirements

- **Read-only remount / `EROFS` during cleanup:** [Safety policy](safety.md) (S2 steps 7–8) specifies stopping writes on failure and cleaning up recorded owned files, but does not define behaviour when a failing flash controller drops into hardware/kernel read-only mode (`EROFS`/`EIO`) during `unlink()`. Cleanup must not retry indefinitely and must record uncleaned owned files clearly.
- **Bounded `draining` timeout across restarts:** [Safety policy](safety.md) (S2 step 7) requires holding the physical lease until termination is confirmed and marking stuck OS calls `draining`, but does not specify a drain timeout or how a wedged kernel I/O call affects lease recovery if the application restarts.
- **Handle-relative / no-follow open flags:** [Safety policy](safety.md) (S2 step 5) refuses symlinks and reparse points before opening output, but does not explicitly mandate `O_NOFOLLOW` / `openat`-style handle-relative I/O on POSIX or `FILE_FLAG_OPEN_REPARSE_POINT` on Windows for every subsequent file operation inside the test directory.
- **Explicit S2 permission when SMART telemetry is absent:** [Contracts](contracts.md) forbids `telemetry_unavailable` in `verify` summaries, and [README](../README.md) implies USB sticks without wear counters are testable, but [Safety policy](safety.md) does not explicitly state that absent SMART/wear telemetry is permitted for S2 when topology and identity are otherwise verified.

### 3. Cross-platform limitations

- **macOS APFS dynamic free space:** In APFS, sibling volumes and local Time Machine snapshots share container space dynamically; `statvfs` free space can shrink mid-run due to external activity, causing `ENOSPC` even when pre-flight reserve checks passed.
- **macOS/Linux Thunderbolt/USB4 NVMe classification:** External USB4/Thunderbolt NVMe enclosures may be reported by the OS bus layer as PCIe/NVMe rather than USB, complicating naive `is_external` checks.
- **Windows drive-letter reuse & `f3write` parity:** Rapid unplug/replug on Windows can reuse the same drive letter (`E:\`), and [Decisions](decisions.md) / [Engines](engines.md) note that upstream `f3` lacks an equivalent reviewed Windows build for strict reserve and cache-flush semantics.
- **Linux bind mounts:** A bind mount can alias a directory on the root filesystem with the same `st_dev` as the source, defeating naive path-prefix checks unless `/proc/self/mountinfo` ancestry is inspected.

### 4. Race conditions

- **Subprocess path-based TOCTOU:** When invoking external engines (`f3write`, `fio`) by directory path rather than open directory file descriptor, a brief TOCTOU window exists between FlashScope's handle verification (S2 step 5) and the child process's `open()` (acknowledged in S2 step 6).
- **OS indexers and antivirus scanners:** Because the application lease (S2 step 4) does not exclude other OS processes, Spotlight, Windows Defender, or file managers can open or lock files in the private test directory, racing with cleanup or triggering `EACCES`.
- **Lost hotplug events:** Rapid unplug/replug during an OS event-queue overflow can leave cached topology stale unless pre-open handle identity checks also verify `session_id` / device identity.

### 5. Ambiguous acceptance criteria

- **"No current user data":** Hidden OS-created directories (`.Trashes`, `.Spotlight-V100`, `.fseventsd`, `System Volume Information`, `lost+found`) exist on freshly formatted drives; the spec does not state whether these are ignored by the user-data check.
- **Clock source for 60-second consent expiry:** [Safety policy](safety.md) (S2 step 4) specifies *"60 seconds before start"* without stating *monotonic* clock, even though [Testing](testing.md) (`T15`) requires monotonic elapsed time against clock rollback.
- **"Recognised external disposable target":** Exact criteria for `is_external` (especially for internal-bus SD card readers vs. external Thunderbolt/USB4 enclosures) are not yet defined.

### 6. Potential data-loss scenarios

- **Address-aliasing wraparound into filesystem metadata:** On counterfeit drives, writing into "free space" can wrap around and overwrite filesystem allocation tables or pre-existing files if any exist.
- **Cleanup filename collision without run-scoped directory + file ID:** If a user already has `0001.h2w` on a drive and FlashScope does not isolate each run in a unique application-owned directory with recorded inode/file-ID checks, cleanup could delete the wrong file.

---

## Recommendations

### Recommendations for Codex (core, policy, and platform implementation)

1. **FS-005 policy evaluator (`crates/core/src/policy`):**
   - Model the four-way action phase (`pre_flight_refusal`, `active_stop`, `cleanup_preserve`, `allow`) and typed `reason_codes` covering all 20 cases in `tests/policy-cases/*.json`.
   - Use monotonic timestamps for the 60-second consent expiry check (`SC-012`) and enforce `generation` matching on every state transition (`SC-001`, `SC-019`).
2. **FS-006 / FS-007–FS-009 supervisor and platform adapters:**
   - Isolate each S2 run inside a freshly created, uniquely named application-owned subdirectory and record file identifiers (inode/file-ID) alongside filenames before any cleanup deletion (`SC-015`).
   - Handle `EROFS`/`EIO` during cleanup gracefully without infinite retries, marking uncleaned files for operator explanation.
   - Use kernel `mountinfo` on Linux (`SC-010`), APFS container membership on macOS (`SC-008`), and `VOLUME_DISK_EXTENTS` + Volume GUIDs on Windows (`SC-003`, `SC-009`).
   - Escape control characters and markup at all local rendering boundaries and exclude raw labels/serials from redacted exports (`SC-018`).

### Recommendations for the project maintainer (specification and ADR decisions)

1. **Clarify "no current user data" in `docs/safety.md`:** Explicitly allowlist known OS-generated metadata directories (`.Trashes`, `.Spotlight-V100`, `.fseventsd`, `System Volume Information`, `lost+found`) and define how FlashScope-owned `B01`/`T01` files are distinguished from user data.
2. **Clarify `state: "refused"` vs. `verdict: "incomplete"`:** Confirm whether `refused` should remain `verdict: "incomplete"` in v1 (relying on `state` and exit code `3`) or whether a future schema version should introduce a distinct refusal verdict.
3. **Specify monotonic clock for consent expiry and `draining` timeout:** Explicitly state in `docs/safety.md` step 4 that the 60-second consent window uses a monotonic clock, and define a bounded `draining` timeout / restart-recovery rule for wedged OS I/O.
4. **Define `is_external` criteria for Thunderbolt/USB4 and internal SD readers:** Establish clear platform rules before `FS-007`–`FS-009` and `FS-015` so internal-bus SD readers and external Thunderbolt enclosures are classified consistently.

# Linux Storage Discovery (`FS-007`)

This document describes the offline-testable Linux storage discovery package under [platform/linux](../../platform/linux/Cargo.toml).

## Architecture

The crate is structured into five strictly separated layers using only the Rust standard library (`edition = "2024"`, `unsafe_code = "forbid"`):

1. **Raw metadata & dependency injection (`raw.rs`):** `RawSysfsBlock`, `RawLinuxSnapshot`, and the `MetadataSource` trait (`InMemoryMetadataSource` for offline tests). Future native Linux collectors implement `MetadataSource` without modifying parsing or topology logic.
2. **Pure parsers (`parser.rs`):** Strict, panic-free decoders for `/sys/class/block/<kname>`, `/proc/self/mountinfo` (including octal escape decoding), `/proc/swaps`, `major:minor` numbers, checked 512-byte sector-to-byte conversion, and Device Mapper `dm/uuid` prefixes (`LVM-`, `CRYPT-`, `mpath-`).
3. **Topology resolution (`topology.rs`):** Builds a deterministic `LinuxTopology` graph, resolves leaf physical disks via `partition_parent` and `slaves/`, detects cycles via DFS coloring (`CyclicGraph`), flags missing parents (`UnresolvedBacking`), detects duplicate `major:minor` and duplicate physical serials, and correlates mounts across the full mount table so `/proc/self/mountinfo` field 4 (`root != "/"`) is never treated as conclusive bind-mount evidence on its own (e.g., Btrfs subvolumes vs. multi-mount bind aliases).
4. **Safety observations (`safety.rs`):** Emits observational `SafetyFlag`s (`RootFilesystemBacking`, `BootOrEfiStorage`, `ActiveSwapDevice`, `ProtectedSiblingPartition`, `CompositeDevice`, `SharedAllocationPool`, `EncryptedMapping`, `BindMountAlias`, `MultipleMountPoints`, `MountNamespaceAmbiguity`, `AmbiguousIdentity`, `UnknownOrIncompleteTopology`, `CyclicOrMalformedTopology`, `ReadOnlyMedia`, `InternalBusProtected`). Authoritative policy decisions remain in `flashscope_core::policy`.
5. **Hotplug events & sessions (`events.rs`, `output.rs`):** `SessionTracker` handles `Attached`, `Removed`, `MediaReplaced`, `PathReused`, and `EventsLost`, incrementing `generation` and invalidating stale sessions on media swap, path reuse, or event loss.

## Validation & Limitations

- **Offline only:** No live `/sys`, `/proc`, device nodes, mounting, or diagnostic utilities are accessed.
- **Workspace checks.** Run `cargo test --locked -p flashscope-platform-linux` from the repository root. Workspace CI includes this crate. The offline tests run on any supported host and do not certify native Linux behaviour.
- **Eligibility scope.** `s2_eligible` is only a preliminary topology observation. A writable mount and superblock, unambiguous backing, no pending rescan and a writable parent are required. Duplicate kernel names, duplicate device numbers and unresolved swap entries conservatively block the snapshot. File-backed swap resolution is deferred. A positive observation never replaces preflight, ownership checks or explicit consent.
- **Remaining native work:** Implement a native `MetadataSource` reading `/sys/class/block`, `/proc/self/mountinfo`, `/proc/swaps`, and `udev` (`libudev`) in a later integration PR, followed by opt-in S0 lab comparison in `FS-015`.

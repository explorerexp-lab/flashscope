# macOS Storage Discovery (`FS-008`)

This document describes the offline-testable macOS storage discovery package under [platform/macos](../../platform/macos/Cargo.toml).

## Architecture

1. **Raw metadata & DI (`raw.rs`):** `RawMacOsDisk`, `RawApfsPhysicalStore`, `RawApfsContainer`, `RawApfsVolume`, `RawMacOsSnapshot`, and `MacOsMetadataSource`.
2. **Pure parsers (`parser.rs`):** Strict `diskN`/`diskNsM`/`diskNsMsK` BSD identifier parsing, protocol classification (`USB`, `Thunderbolt`, `USB4`, `NVMe`, `PCI`, `SATA`, `SD`, `AppleFabric`, `DiskImage`), APFS roles (`System`, `Data`, `Preboot`, `Recovery`, `VM`, `Snapshot`), and explicit `SmartAvailability` (`Supported`, `UnavailableUsbBridge`, `Unsupported`, `Unknown`).
3. **Topology resolution (`topology.rs`):** Resolves `Physical disk -> partition -> APFS physical store -> container -> volume -> mount`, multi-store Fusion/APFS containers, shared-pool sibling counts, local snapshots, cycle detection, and duplicate BSD/registry/UUID/serial/mount anomalies.
4. **Safety observations (`safety.rs`):** Never infers S2 eligibility from `!is_internal` alone; flags external boot disks, active system/data/preboot/recovery/VM volumes, EFI, FileVault/encryption, shared APFS containers, multi-store containers, disk images, read-only parents/volumes, missing mounts, and `RescanRequired`.
5. **Events (`events.rs`, `output.rs`):** `MacOsSessionTracker` handles `DiskAppeared`, `DiskDisappeared`, `MediaReplaced`, `BsdNameReused`, and `EventsLost`.

## Limitations & Remaining Native Work

- **No KEXTs or lowered security:** External USB SMART is explicitly modeled as `UnavailableUsbBridge` on Apple Silicon and modern macOS.
- **Remaining native work:** Implement a native `MacOsMetadataSource` using `objc2-disk-arbitration` and `IOKit` in a later integration PR, followed by opt-in S0 lab validation in `FS-015`.

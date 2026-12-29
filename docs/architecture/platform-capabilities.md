# Platform Capabilities & Telemetry Availability Proposal

## Capability Model

Every target carries per-operation `CapabilityRecord`s matching [architecture.md](../architecture.md):
- `operation`: `InspectTopology`, `QuerySmart`, `VerifyFreeSpace`, `Benchmark`, `RetentionCheck`
- `state`: `Available`, `Unsupported`, `PermissionDenied`, `Unsafe`, `Unknown`, `EngineMissing`
- `reason_code`, `provenance`, `scope`, `observed_at_monotonic`

## Cross-Platform Capability Differences

| Capability | Linux (`FS-007`) | macOS (`FS-008`) | Windows (`FS-009`) |
|---|---|---|---|
| **Unprivileged S0 topology** | `sysfs` + `/proc/self/mountinfo` + `/proc/swaps` + `udev` | `DiskArbitration` + `IOKit` `IOMedia` | `SetupAPI` + `FindFirstVolumeW` + `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` |
| **Composite pool resolution** | `sysfs` `slaves/` + `dm/uuid` + `md/` | `AppleAPFSContainer` child enumeration + physical stores | `NumberOfDiskExtents > 1` + WMI `MSFT_VirtualDisk` (`BusTypeSpaces`) |
| **Bind / reparse / alias detection** | Mount-graph correlation (`major:minor` + `mountinfo` `root`) | Mount-point collision + firmlink/APFS role checks | `FILE_ATTRIBUTE_REPARSE_POINT` + normalized path boundary prefix |
| **External USB SMART (S1)** | Bridge-dependent (SAT, typically requires `CAP_SYS_RAWIO`) | **Unsupported** by default (`UnavailableUsbBridge`, no KEXTs) | Bridge-dependent (SAT / `IOCTL_STORAGE_PROTOCOL_COMMAND`, typically Admin) |
| **S2 eligibility prerequisite** | Single external `Usb`/`MmcSd` leaf, mounted, writable, no siblings/cycles | Single external non-boot, non-shared-APFS, mounted, writable | Single external `Usb`/`Sd`/`Mmc` disk, single extent, no pagefile/OS/siblings |

## Failure Modes

- **Silent SMART absence conflated with health:** `SmartAvailability::UnavailableUsbBridge` must emit `telemetry_unavailable` in S1 inspection and never imply healthy hardware.
- **Unprivileged vs. Admin capability drift:** On Windows and Linux, S0 discovery may succeed unprivileged while S1 SMART fails with `PermissionDenied`; both states must be surfaced separately.

# Cross-Platform Storage Discovery Architecture — Overview

This technical feasibility study evaluates OS-level storage discovery, topology resolution, hotplug monitoring, and Rust ecosystem dependencies for FlashScope's platform adapters ([FS-007](../../backlog.md), [FS-008](../../backlog.md), and [FS-009](../../backlog.md)).

> [!NOTE]
> All findings are derived from authoritative OS documentation and upstream Rust crate repositories. No physical storage devices were accessed, no privileged commands were executed, and no production adapter code or dependency changes were introduced.

## Executive Summary

| Dimension | Windows (`FS-009`) | macOS (`FS-008`) | Linux (`FS-007`) |
|---|---|---|---|
| **Primary topology API** | Win32 `DeviceIoControl` (`IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`, `IOCTL_STORAGE_QUERY_PROPERTY`) + Volume GUIDs | `DiskArbitration` (`DADiskCopyDescription`, `DADiskCopyIOMedia`) + `IOKit` registry tree | `sysfs` (`/sys/class/block`, `slaves/`, `holders/`) + `/proc/self/mountinfo` |
| **Secondary / composite API** | Windows Storage Management WMI (`Root\Microsoft\Windows\Storage`: `MSFT_StoragePool`, `MSFT_VirtualDisk`) | `IOKit` `AppleAPFSContainer` / `AppleAPFSVolume` service ancestry | `udev` (`libudev` / netlink) and optional `UDisks2` D-Bus (`org.freedesktop.UDisks2`) |
| **Hotplug event source** | `CM_Register_Notification` (`cfgmgr32.h`, no `HWND` required) | `DARegisterDiskAppearedCallback` / `DARegisterDiskDisappearedCallback` | `udev::MonitorBuilder` (or `UDisks2` `ObjectManager` signals) |
| **Unprivileged S0 discovery** | Mostly yes for volume/disk properties; raw disk handles & some IOCTLs need elevated/special access | Yes (`DiskArbitration` and `IOKit` registry reads are unprivileged) | Yes (`sysfs`, `mountinfo`, `udev` properties, and `UDisks2` reads are unprivileged) |
| **External USB SMART** | Bridge-dependent (SAT / vendor pass-through via `IOCTL_STORAGE_PROTOCOL_COMMAND` / SCSI pass-through) | Blocked by default on USB (`IOATASMARTInterface` / `IONVMeSMARTInterface` do not bind to USB mass storage; Apple Silicon restricts legacy kernel extensions by default) | Bridge-dependent (SAT / `smartctl -d sat` or NVMe pass-through) |
| **Key safety hazard** | Drive-letter reuse, folder mounts, multi-extent volumes (`NumberOfDiskExtents > 1`), Storage Spaces | Shared APFS container free-space pools, external Thunderbolt/USB4 boot disks, reader card swaps | Bind mounts including whole filesystem aliases, `dm-crypt`/LVM/MD stacking, `udev` queue overflow |

## Verified Facts vs. Assumptions vs. Recommendations

Each platform document and the dependency evaluation separate:
- **Verified facts:** Directly observed in Microsoft Learn, Apple Developer Documentation, Linux kernel / `storaged.org` documentation, or upstream crate metadata.
- **Assumptions:** Engineering inferences about edge-case driver or bridge behaviour that require S0 lab verification on real hardware in `FS-015`.
- **Recommendations:** Concrete adapter design guidance for `FS-007`, `FS-008`, and `FS-009` that preserves [the safety policy](../../safety.md) and [the architecture boundaries](../../architecture.md).

## Study Index

- [Windows Storage Discovery](windows.md)
- [macOS Storage Discovery](macos.md)
- [Linux Storage Discovery](linux.md)
- [Rust Ecosystem Evaluation](rust-dependencies.md)
- [Unified Topology Proposal](topology-proposal.md)
- [Platform Compatibility Matrix](compatibility-matrix.md)
- [Authoritative References](references.md)

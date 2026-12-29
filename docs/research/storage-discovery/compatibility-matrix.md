# Cross-Platform Capability & Compatibility Matrix

These are design expectations. No hardware combination has been certified.

Legend: **Supported (Unprivileged)** = works without root/Administrator · **Partial / Bridge-Dependent** = depends on driver/enclosure · **Elevated Required** = needs root/Administrator · **Unsupported** = blocked by OS architecture.

| Capability | Windows (`FS-009`) | macOS (`FS-008`) | Linux (`FS-007`) |
|---|---|---|---|
| **Whole-disk & partition enumeration** | Supported (Unprivileged) via `SetupAPI` + `FindFirstVolumeW` + `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` | Supported (Unprivileged) via `DiskArbitration` + `IOKit` `IOMedia` | Supported (Unprivileged) via `sysfs` `/sys/class/block` + `udev` |
| **Volume-to-physical-disk mapping** | Supported (Unprivileged) via `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` | Supported (Unprivileged) via `DADiskCopyIOMedia` + `IORegistryEntryGetParentEntry` | Supported (Unprivileged) via `sysfs` `slaves/` + `major:minor` |
| **Composite / pool detection** | Supported via `NumberOfDiskExtents > 1` + WMI `MSFT_VirtualDisk` (Storage Spaces) | Supported via `AppleAPFSContainer` child volume enumeration | Supported via `sysfs` `slaves/` + `dm/uuid` (`LVM-`, `CRYPT-`) + `md/` |
| **Bind mount / reparse detection** | Supported via `GetFileAttributesW` (`FILE_ATTRIBUTE_REPARSE_POINT`) + Volume GUID | N/A (APFS firmlinks/mounts via `statfs` / `DiskArbitration`) | Partial. Correlate mount IDs, ancestry, roots and backing devices |
| **External boot detection** | Resolve the Windows directory volume dynamically and protect EFI and system extents | Supported via `/` & `/System/Volumes/Data` + APFS roles | Supported via `/`, `/boot`, `/proc/swaps` backing resolution |
| **Hotplug & card-swap events** | Supported (Unprivileged) via `CM_Register_Notification` (no `HWND`) | Supported (Unprivileged) via `DASession` callbacks | Supported (Unprivileged) via `udev_monitor` (handle `ENOBUFS` event loss) |
| **Internal NVMe / SATA SMART** | Elevated Required for raw pass-through (`\\.\PhysicalDriveN`); limited prediction unprivileged | Supported (`IONVMeSMARTInterface` / `IOATASMARTInterface`) | Elevated Required (`CAP_SYS_RAWIO` / `disk` group, or `UDisks2` Polkit) |
| **External USB SMART** | Partial / Bridge-Dependent (SAT / vendor pass-through, usually Elevated) | **Unsupported** by default (USB mass storage lacks SMART interfaces; Apple Silicon restricts legacy kernel extensions by default) | Partial / Bridge-Dependent (SAT via `smartctl`, Elevated Required) |
| **Thunderbolt / USB4 NVMe SMART** | Partial / Driver-Dependent (`IOCTL_STORAGE_PROTOCOL_COMMAND`, Elevated) | Supported (`IONVMeSMARTInterface` when PCIe-tunneled) | Partial / Elevated Required (`/dev/nvme*`) |

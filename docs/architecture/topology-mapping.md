# Cross-Platform Topology Mapping Proposal

This document defines how `platform/linux`, `platform/macos`, and `platform/windows` outputs map into the unified topology graph and `flashscope_core::policy::InventorySnapshot`.

## Mapping Table

| Unified Concept | Linux (`FS-007`) | macOS (`FS-008`) | Windows (`FS-009`) |
|---|---|---|---|
| **Physical medium** | `DeviceKind::PhysicalDisk(bus)` | `ParsedMacOsDisk` (`media_whole == true`) | `ParsedDisk` (`\\.\PhysicalDriveN`) |
| **Partition** | `DeviceKind::Partition` (`partition_parent`) | Non-APFS slice (`diskNsM`) or APFS store backing | `ParsedPartition` (`disk_number`, `partition_number`) |
| **Container / pool** | `Lvm`, `MdRaid`, `DmCrypt`, `Multipath`, `Loop` | `RawApfsContainer` (`AppleAPFSContainer`) | `RawStoragePool` (`StorageSpaces`), `VirtualDisk` |
| **Volume** | Block device + `ResolvedMount` | `ParsedApfsVolume` or direct slice | `ParsedVolume` (`\\?\Volume{GUID}\`) |
| **Physical extents** | Implicit 1:1 or `slaves/` leaf set | `physical_store_bsds` -> `backing_physical_disks` | `Vec<ParsedExtent>` (`StartingOffset`, `ExtentLength`) |
| **OS boot/system check** | `/`, `/sysroot`, `/boot`, `/boot/efi`, `/proc/swaps` | `/`, `/System/Volumes/*`, `System`/`Data`/`Preboot`/`Recovery`/`VM`, EFI | Dynamic `windows_system_root` + `pagefile_paths` + EFI/Recovery/MSR |

## Migration Proposal for Codex

1. Define a shared `crates/topology` (or `crates/app::topology`) trait `PlatformDiscoveryAdapter` with `discover(&mut self) -> Result<UnifiedInventory, DiscoveryError>`.
2. Implement thin translation shims in `platform/{linux,macos,windows}` converting `DiscoveryOutput` / `MacOsDiscoveryOutput` / `WindowsDiscoveryOutput` into `UnifiedInventory` and `flashscope_core::policy::InventorySnapshot`.
3. Keep raw OS structs private to each `platform/*` crate once unified types stabilize.

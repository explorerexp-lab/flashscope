# Windows Storage Discovery (`FS-009`)

This document describes the offline-testable Windows storage discovery package under [platform/windows](../../platform/windows/Cargo.toml).

## Architecture

The crate is structured into five strictly separated layers using only the Rust standard library (`edition = "2024"`, `unsafe_code = "forbid"`):

1. **Raw metadata & dependency injection (`raw.rs`):** `RawPhysicalDisk`, `RawDiskExtent`, `RawPartition`, `RawVolume`, `RawStoragePool`, `RawWindowsSnapshot`, and `WindowsMetadataSource` (`InMemoryWindowsSource` for offline tests). Future native collectors implement `WindowsMetadataSource` without modifying parsing or topology logic.
2. **Pure parsers & validators (`parser.rs`):** Strict, panic-free validation for `\\.\PhysicalDriveN`, canonical `\\?\Volume{GUID}\` normalization, drive-letter extraction, checked `StartingOffset + ExtentLength` overflow detection (`ExtentOverflow`), `BusType`, and `PartitionRole`.
3. **Topology resolution (`topology.rs`):** Resolves physical disks, partitions, multi-extent volumes (both multiple extents on a single disk and volumes spanning multiple disks), Storage Spaces (`MSFT_StoragePool` -> `MSFT_PhysicalDisk` expansion), virtual disks, duplicate disk numbers/GUIDs/drive letters/serials, conflicting mount aliases, and dynamic OS-role resolution (`windows_system_root` and `pagefile_paths` — never assuming Windows is installed on `C:`).
4. **Safety observations (`safety.rs`):** Emits observational `WindowsSafetyFlag`s (`WindowsSystemVolume`, `BootOrEfiPartition`, `RecoveryOrMsrPartition`, `ActivePagefileVolume`, `ProtectedSiblingPartition`, `MultipleExtentsOnDisk`, `MultiDiskSpanningVolume`, `StorageSpacesPool`, `VirtualDisk`, `BitLockerProtected`, `ReparsePointOrMountAlias`, `MultipleMountPaths`, `NoMountedVolume`, `ReadOnlyMediaOrVolume`, `AmbiguousIdentity`, `UnknownOrIncompleteTopology`, `InternalBusProtected`, `RescanRequired`). Authoritative policy decisions remain in `flashscope_core::policy`.
5. **Hotplug events & sessions (`events.rs`, `output.rs`):** `WindowsSessionTracker` handles `Attached`, `Removed`, `MediaReplaced`, `DriveLetterReused`, `VolumeGuidChanged`, and `EventsLost`, incrementing `generation` and invalidating stale sessions.

## Validation & Limitations

- **Offline only:** No live Win32, `DeviceIoControl`, SetupAPI, WMI, or physical drive access occurs.
- **Toolchain note:** `cargo` and `rustc` are not installed on this host, so Rust compilation, Clippy, formatting, and test execution must be run in CI or a Rust-equipped environment.
- **Remaining native work:** Implement a native `WindowsMetadataSource` using `windows` / `windows-sys` (`FindFirstVolumeW`, `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`, `IOCTL_STORAGE_QUERY_PROPERTY`, `Root\Microsoft\Windows\Storage` `MSFT_VirtualDisk`, and `CM_Register_Notification`) in a later integration PR, followed by opt-in S0 lab validation in `FS-015`.

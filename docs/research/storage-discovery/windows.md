# Windows Storage Discovery (`FS-009`)

## Verified Facts

### 1. Volume GUIDs, Folder Mounts, and Drive-Letter Reuse
- Windows volumes are uniquely identified at the OS level by Volume GUID paths (`\\?\Volume{GUID}\`), enumerated via `FindFirstVolumeW` / `FindNextVolumeW` and `GetVolumePathNamesForVolumeNameW`.
- Drive letters (e.g., `E:\`) are mutable user-facing mount points that Windows can immediately reassign to a newly attached device after unplugging another. Volumes can also be mounted into NTFS folders (reparse points) without a drive letter.

### 2. Physical Disk Mapping (`DeviceIoControl`)
- **`IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`** (`winioctl.h` / `ntddvol.h`): Sent to a volume handle (e.g., `\\.\E:` or `\\?\Volume{GUID}` without trailing backslash) to retrieve `VOLUME_DISK_EXTENTS` (`NumberOfDiskExtents` and an array of `DISK_EXTENT` structs containing `DiskNumber`, `StartingOffset`, and `ExtentLength`).
  - If `NumberOfDiskExtents > 1`, the volume has multiple extents, possibly on the same disk, (multi-extent / dynamic disk / Storage Spaces) and must be blocked for S2 per [the safety policy](../../safety.md).
- **`IOCTL_STORAGE_QUERY_PROPERTY`** (`winioctl.h`): Queries `STORAGE_PROPERTY_QUERY` (`StorageDeviceProperty` -> `STORAGE_DEVICE_DESCRIPTOR`, `StorageAdapterProperty`, `StorageDeviceUniqueIdProperty`). Can be issued to a physical disk handle (`\\.\PhysicalDriveN`) or forwarded through a volume handle to obtain `BusType` (e.g., `BusTypeUsb`, `BusTypeNvme`, `BusTypeSata`), `VendorId`, `ProductId`, `SerialNumber`, and `RemovableMedia`.

### 3. SetupAPI & Configuration Manager Hotplug (`CM_Register_Notification`)
- **SetupAPI (`SetupDiGetClassDevsW`, `SetupDiEnumDeviceInterfaces`):** Enumerates `GUID_DEVINTERFACE_DISK` and `GUID_DEVINTERFACE_VOLUME` device paths and instance IDs (`SP_DEVINFO_DATA`).
- **`CM_Register_Notification` (`cfgmgr32.h`):** Registers PnP callbacks (`CM_NOTIFY_FILTER_TYPE_DEVICEINTERFACE`, `CM_NOTIFY_FILTER_TYPE_DEVICEHANDLE`) without requiring a Win32 window handle (`HWND`), making it suitable for headless CLI and background service architectures (`CM_Unregister_Notification` for cleanup).

### 4. Storage Spaces (`Root\Microsoft\Windows\Storage`)
- The Windows Storage Management API WMI/CIM namespace (`Root\Microsoft\Windows\Storage`, `storagewmi.mof`) exposes `MSFT_StoragePool`, `MSFT_VirtualDisk`, `MSFT_PhysicalDisk`, and association classes `MSFT_StoragePoolToVirtualDisk` and `MSFT_VirtualDiskToPhysicalDisk`.
- A Storage Spaces virtual disk presents as a single `PhysicalDriveN` to `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` (`NumberOfDiskExtents == 1` on the virtual disk), even though it is backed by a multi-disk `MSFT_StoragePool`. Relying solely on `VOLUME_DISK_EXTENTS` without checking `MSFT_VirtualDisk` or `BusTypeStorageSpaces` (`BusTypeSpaces`) risks misclassifying a composite virtual disk as a single physical medium.

### 5. USB Identification and SMART / NVMe Telemetry
- USB mass-storage descriptors (`VID`/`PID`, USB serial) are exposed via PnP device instance IDs (`USB\VID_xxxx&PID_xxxx\...`) and `IOCTL_STORAGE_QUERY_PROPERTY`. USB bridges may omit or duplicate `SerialNumber` in `STORAGE_DEVICE_DESCRIPTOR`.
- **`IOCTL_STORAGE_PROTOCOL_COMMAND`** (`winioctl.h` / `ntddstor.h`): Supports vendor/protocol pass-through (such as NVMe Admin commands) on supported Windows 10/11 drivers.
- **`IOCTL_STORAGE_PREDICT_FAILURE`** and `STORAGE_QUERY_PROPERTY` (`StorageDeviceTemperatureProperty`, `StorageDeviceSeekPenaltyProperty`) provide limited unprivileged/standard health metadata, while raw ATA/NVMe SMART pass-through (`IOCTL_ATA_PASS_THROUGH`, `IOCTL_SCSI_PASS_THROUGH_DIRECT`, `IOCTL_STORAGE_PROTOCOL_COMMAND`) typically requires `GENERIC_READ | GENERIC_WRITE` on `\\.\PhysicalDriveN`, which requires Administrator privileges on Windows.

## Assumptions

- On standard Windows 10/11 desktops, querying volume extents and `StorageDeviceProperty` on a mounted volume handle works unprivileged for basic metadata, whereas opening `\\.\PhysicalDriveN` for raw SMART pass-through requires elevation (to be verified in `FS-015` S0 lab comparison).
- Some USB-to-NVMe bridges (e.g., Realtek RTL9210, ASMedia ASM2362) expose `BusTypeUsb` and block `IOCTL_STORAGE_PROTOCOL_COMMAND` unless vendor/SAT SCSI pass-through is used.

## Recommendations for `FS-009`

1. **Never key identity on drive letters:** Always resolve `MountPoint` -> `Volume GUID` -> `VOLUME_DISK_EXTENTS` -> `PhysicalDriveN` -> `STORAGE_DEVICE_DESCRIPTOR` + WMI/CIM `MSFT_VirtualDisk` check.
2. **Detect Storage Spaces explicitly:** Check both `BusType == BusTypeSpaces` and `Root\Microsoft\Windows\Storage` (`MSFT_VirtualDisk`) so Storage Spaces are classified as composite (`inspection-only` / S2 blocked).
3. **Use `CM_Register_Notification`:** Avoid legacy `RegisterDeviceNotification` (`HWND`-coupled) so the adapter stays UI-independent.
4. **Reject reparse points / folder mounts for S2:** Verify `GetFileAttributesW` (`FILE_ATTRIBUTE_REPARSE_POINT`) and Volume GUID ancestry before S2 directory creation.

Resolve the running Windows directory via `GetSystemWindowsDirectoryW`, then map its containing volume to all backing extents. Never assume a drive letter. Resolve boot, recovery and paging storage separately. Unknown mappings block S2.

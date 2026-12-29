# Authoritative References

## Windows (`FS-009`)
- Microsoft Learn — `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS`: https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-ioctl_volume_get_volume_disk_extents
- Microsoft Learn — `VOLUME_DISK_EXTENTS` structure: https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-volume_disk_extents
- Microsoft Learn — `IOCTL_STORAGE_QUERY_PROPERTY`: https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-ioctl_storage_query_property
- Microsoft Learn — `IOCTL_STORAGE_PROTOCOL_COMMAND`: https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-ioctl_storage_protocol_command
- Microsoft Learn — `CM_Register_Notification`: https://learn.microsoft.com/en-us/windows/win32/api/cfgmgr32/nf-cfgmgr32-cm_register_notification
- Microsoft Learn — Windows Storage Management API (`MSFT_StoragePool`, `MSFT_VirtualDisk`): https://learn.microsoft.com/en-us/previous-versions/windows/desktop/stormgmt/windows-storage-management-api-portal

## macOS (`FS-008`)
- Apple Developer Documentation — Disk Arbitration Framework (`DADiskCopyDescription`, `DADiskCopyIOMedia`): https://developer.apple.com/documentation/diskarbitration
- Apple Developer Archive — Disk Arbitration Programming Guide: https://developer.apple.com/library/archive/documentation/DriversKernelHardware/Conceptual/DiskArbitrationProgGuide/index.html
- Apple Developer Documentation — I/O Kit Framework (`IOMedia`, `IOATASMARTInterface`, `IONVMeSMARTInterface`): https://developer.apple.com/documentation/iokit
- Apple Developer Documentation — DriverKit & System Extensions (Apple Silicon KEXT deprecation context): https://developer.apple.com/documentation/driverkit

## Linux (`FS-007`)
- Linux Kernel Documentation — `sysfs` block devices & `/proc/[pid]/mountinfo`: https://docs.kernel.org/filesystems/proc.html
- Linux `man-pages` — `proc_pid_mountinfo(5)`: https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html
- UDisks2 D-Bus API Reference (`org.freedesktop.UDisks2`): https://storaged.org/doc/udisks2-api/latest/
- `util-linux` — `lsblk(8)`: https://man7.org/linux/man-pages/man8/lsblk.8.html

## Rust Ecosystem
- `nusb` (`MIT OR Apache-2.0`): https://github.com/kevinmehall/nusb
- `windows-rs` / `windows-sys` (`MIT OR Apache-2.0`): https://github.com/microsoft/windows-rs
- `sysinfo` (`MIT`): https://github.com/GuillaumeGomez/sysinfo
- `udev` (`MIT`): https://github.com/Smithay/udev-rs
- `zbus` (`MIT`): https://github.com/z-galaxy/zbus
- `objc2` / `objc2-disk-arbitration` (`MIT OR Apache-2.0`): https://github.com/madsmtm/objc2
- `core-foundation-rs` (`MIT OR Apache-2.0`): https://github.com/servo/core-foundation-rs
- `io-kit-sys` (`MIT OR Apache-2.0`): https://github.com/icholy/io-kit-sys

## Safety review sources

- [Windows directory resolution](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemwindowsdirectoryw)
- [Linux mount fields](https://www.man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html)
- [Apple kernel extension security](https://support.apple.com/en-ie/guide/security-pdf/sec8e454101b/web)

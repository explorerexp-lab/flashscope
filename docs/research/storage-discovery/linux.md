# Linux Storage Discovery (`FS-007`)

## Verified Facts

### 1. `sysfs` Block Hierarchy (`/sys/class/block` and `/sys/block`)
- Every block device (physical disk, partition, loop, MD RAID, Device Mapper `dm-N`) appears under `/sys/class/block/<kname>/`:
  - `dev` (`major:minor`), `size` (512-byte sectors), `ro` (read-only flag), `removable`.
  - `device` symlink points to the bus parent (USB, NVMe/PCIe, SCSI/SATA) for whole physical disks.
  - **`slaves/`** directory contains symlinks to all underlying backing block devices (e.g., `/sys/class/block/dm-0/slaves/sda1`).
  - **`holders/`** directory contains symlinks to upper-level consumer devices (e.g., `/sys/class/block/sda1/holders/dm-0`).
  - Reading `slaves/` recursively resolves LVM, `dm-crypt`/LUKS, MD RAID (`mdN`), and multipath graphs back to physical leaf disks without root privileges.

### 2. `udev` and `libudev`
- `udev` enriches kernel `sysfs` nodes with probed metadata (`ID_BUS`, `ID_SERIAL`, `ID_SERIAL_SHORT`, `ID_WWN`, `ID_MODEL`, `ID_VENDOR`, `ID_FS_TYPE`, `ID_FS_UUID`, `DM_UUID`, `DM_NAME`) and provides a netlink-based event monitor (`udev_monitor`) for `add`, `remove`, and `change` uevents.
- `udev_monitor` can drop events under socket buffer overflow (`ENOBUFS`), which aligns with FlashScope's `DeviceEventsLost` policy requirement (increment generation and force full rescan).

### 3. `UDisks2` D-Bus API (`org.freedesktop.UDisks2`)
- System bus service exposing `org.freedesktop.DBus.ObjectManager`:
  - `org.freedesktop.UDisks2.Drive` (`/org/freedesktop/UDisks2/drives/*`): physical drive attributes, `Removable`, `Ejectable`, `ConnectionBus`, `Serial`, `WWN`.
  - `org.freedesktop.UDisks2.Block` (`/org/freedesktop/UDisks2/block_devices/*`): `Device`, `Drive`, `CryptoBackingDevice`, `IdUUID`, `IdType`.
  - `org.freedesktop.UDisks2.Filesystem`: `MountPoints`, `Mount()`, `Unmount()`.
- **Limitation:** `UDisks2` is an optional desktop/system daemon; minimal containers, headless servers, or embedded Linux environments may not run `udisksd`.

### 4. `lsblk` (`util-linux`)
- `lsblk --json -o NAME,KNAME,MAJ:MIN,FSTYPE,MOUNTPOINT,PKNAME,TYPE,TRAN,SERIAL,WWN` aggregates `sysfs`, `udev`, and `mountinfo` into JSON.
- Useful as a reference in S0 lab verification, though direct `sysfs` + `udev` + `mountinfo` reading avoids spawning an external subprocess for basic topology discovery.

### 5. Mount Namespaces and Bind Mounts (`/proc/self/mountinfo`)
- `/proc/self/mountinfo` exposes per-process mount namespace state with 11+ fields:
  `mount_id parent_id major:minor root mount_point mount_options optional_fields - fs_type mount_source super_options`
- **Bind mount detection:** For a full filesystem mount, field 4 (`root`) is `/`. For a bind mount of a subdirectory (e.g., `/var/lib/app` bound to `/mnt/target`), field 4 (`root`) is `/var/lib/app` (`!= "/"`), and `major:minor` (field 3) matches the backing filesystem's `st_dev`. Checking only `/etc/mtab` or path prefixes misses bind mounts and mount-namespace aliasing.

### 6. Device Mapper, LVM, RAID, and `dm-crypt`
- `dm-N` nodes expose `/sys/class/block/dm-N/dm/uuid` (prefixes: `LVM-...`, `CRYPT-LUKS1-...`, `CRYPT-LUKS2-...`, `mpath-...`) and `/sys/class/block/dm-N/dm/name`, plus `slaves/` pointing to backing partitions/disks.
- MD RAID (`/sys/class/block/mdN/md/level`, `slaves/`) exposes multi-disk arrays.
- Swap devices are listed in `/proc/swaps`.

## Assumptions

- `sysfs` (`/sys/class/block`) and `/proc/self/mountinfo` are readable unprivileged on standard Linux distributions, though hardened `hidepid` or container/LSM profiles (AppArmor/SELinux/Flatpak sandboxes) may restrict `/sys` or `udev` socket access.
- Running `smartctl` (S1) for ATA/NVMe SMART still requires `CAP_SYS_RAWIO` / `CAP_SYS_ADMIN` or `disk` group access, or `UDisks2` Polkit authorization.

## Recommendations for `FS-007`

1. **Make `sysfs` + `/proc/self/mountinfo` + `udev` the primary discovery path:** Do not require `UDisks2` as a hard dependency; treat `UDisks2` as optional enrichment when available.
2. **Walk `slaves/` recursively to leaf physical disks:** Any volume with `> 1` leaf physical disk, `dm/uuid` starting with `CRYPT-` or `LVM-`, or `md/` backing must be marked composite/encrypted (`S2` blocked).
3. **Resolve the mount graph.** Field 4 describes the filesystem root exposed by this mount. A whole-filesystem bind can also show `/`, and a subvolume can show another root. Check mount IDs, parents, root, device numbers and protected aliases in the current namespace. Deny S2 if the relationship remains uncertain.
4. **Handle `udev` `ENOBUFS` explicitly:** Map monitor receive errors to `DeviceEventsLost` and trigger a full `sysfs` rescan with incremented generation.

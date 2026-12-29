# macOS Storage Discovery (`FS-008`)

## Verified Facts

### 1. Disk Arbitration (`DiskArbitration.framework`)
- **`DADiskCopyDescription(_:)`** returns a `CFDictionaryRef` with authoritative volume and media metadata without parsing raw `IOKit` paths manually:
  - `kDADiskDescriptionMediaWholeKey`: `kCFBooleanTrue` for whole disks/containers (e.g., `/dev/disk2`), `false` for slices/partitions (`/dev/disk2s1`).
  - `kDADiskDescriptionDeviceInternalKey`, `kDADiskDescriptionDeviceProtocolKey`, `kDADiskDescriptionMediaRemovableKey`, `kDADiskDescriptionMediaEjectableKey`, `kDADiskDescriptionVolumeUUIDKey`, `kDADiskDescriptionVolumePathKey`, `kDADiskDescriptionVolumeKindKey`.
- **`DADiskCopyIOMedia(_:)`** and **`DADiskCreateFromIOMedia`** bridge `DADiskRef` directly to `IOKit`'s `io_service_t` (`IOMedia`) object.
- **Hotplug events:** `DASessionCreate` + `DARegisterDiskAppearedCallback`, `DARegisterDiskDisappearedCallback`, and `DARegisterDiskDescriptionChangedCallback` deliver real-time mount, eject, and card-swap events.

### 2. IOKit Registry Ancestry & Physical Mapping
- Walking the `IOService` parent chain (`IORegistryEntryGetParentEntry`) from an `IOMedia` node resolves the full stack:
  `IOMedia` (volume/slice) -> `AppleAPFSVolume` -> `AppleAPFSContainer` -> `AppleAPFSMedia` -> `IOBlockStorageDriver` -> `IOBlockStorageDevice` / `IOUSBMassStorageInterfaceNub` / `IONVMeController` -> `IOUSBHostDevice` / `IOPCIDevice`.
- Hardware model, vendor, USB `idVendor`/`idProduct`, and serial numbers live on the `IOBlockStorageDevice` / `IOUSBHostDevice` / `IOPCIDevice` ancestor nodes.

### 3. APFS Containers and Shared Allocation Pools
- On macOS, an APFS physical store (`AppleAPFSMedia`) hosts an `AppleAPFSContainer` (`diskX`), which can contain multiple `AppleAPFSVolume` nodes (`diskXs1`, `diskXs2`, ...) sharing a single dynamic allocation pool and local snapshots.
- Enumerating children of `AppleAPFSContainer` in `IOKit` (or checking `APFSVolume` siblings under the same container `UUID`) reliably detects shared-pool volumes even when one volume is empty.

### 4. External Boot Device Identification
- A macOS system can boot from an external USB-C or Thunderbolt/USB4 SSD (`kDADiskDescriptionDeviceInternalKey == false`).
- Boot/system status is identified by checking whether the volume (or a sibling volume in the same APFS container / physical medium) is mounted at `/`, `/System/Volumes/Data`, or `/System/Volumes/Preboot`, or has `APFS` roles `System`, `Data`, `Preboot`, `Recovery`, `VM`.

### 5. Apple Silicon & External USB SMART Limitations
- **Native internal & Thunderbolt/USB4 NVMe:** `IOKit` binds `IONVMeSMARTInterface` (and on older Intel SATA, `IOATASMARTInterface`) directly to PCIe/NVMe nodes, enabling unprivileged/standard SMART reads.
- **USB mass storage (Intel & Apple Silicon):** External USB-to-SATA/NVMe bridges attach as `IOUSBHostDevice` -> `IOUSBMassStorageClass`, which does **not** expose `IOATASMARTInterface` or `IONVMeSMARTInterface`. Consequently, `diskutil` and `IOKit` report SMART as unsupported for USB drives.
- **Apple Silicon KEXT restriction:** Legacy third-party SAT SMART kernel extensions (`SATSMARTDriver`) are blocked by default on Apple Silicon (`arm64`) under standard security policies (DriverKit / user-space `IOUSBHostInterface` would be required, and support varies by bridge chipset).

## Assumptions

- Thunderbolt/USB4 NVMe enclosures that tunnel PCIe directly may report `DeviceProtocol = "NVMe"` or `"PCI"` while `DeviceInternal` is `false`; the adapter must not assume external drives are always `"USB"`.
- Multi-slot USB card readers keep the `IOUSBHostDevice` connection alive while `IOMedia` disappears/reappears on card swap; `DADisk` BSD names (`diskN`) can be reused immediately.

## Recommendations for `FS-008`

1. **Use `DiskArbitration` + `IOKit` together:** Use `DiskArbitration` for hotplug callbacks and volume descriptions, and `DADiskCopyIOMedia` + `IORegistryEntryGetParentEntry` to walk the complete physical ancestry.
2. **Block shared APFS containers for S2:** Count all `AppleAPFSVolume` siblings under the parent `AppleAPFSContainer` and check for local snapshots; any container with `> 1` volume or protected roles (`System`, `Data`, `Recovery`, `VM`, `Preboot`) blocks S2.
3. **Treat missing USB SMART as normal `telemetry_unavailable`:** Never infer drive failure or bridge-guess via legacy KEXTs on macOS.
4. **Bind sessions to `IOMedia` registry entry ID + `DADisk` UUID:** Never rely on `/dev/diskN` or `/Volumes/<Name>` alone across card swaps.

FlashScope must not require disabling platform protections or enabling legacy kernel extensions to obtain telemetry. Treat unsupported combinations as unavailable.

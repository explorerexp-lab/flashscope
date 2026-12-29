# Proposed Unified Cross-Platform Storage Topology

> [!NOTE]
> This is an architectural design proposal synthesizing `platform/linux` (`FS-007`), `platform/macos` (`FS-008`), and `platform/windows` (`FS-009`). It does not establish an authoritative public contract; Codex will independently review and implement the final shared abstraction.

## Directed Graph Model

```mermaid
flowchart LR
    Conn[Connection] --> Media[PhysicalMedium]
    Media --> Part[Partition]
    Part --> Map[MappingOrContainer]
    Media --> Map
    Map --> Vol[Volume]
    Vol --> Mount[MountPoint]
    Sess[DeviceSession + Generation] -. binds .-> Media
    Cap[CapabilityRecord] -. annotates .-> Media
```

## Proposed Core Entities

1. **`ConnectionNode`:** `connection_id`, `bus_type` (`Usb`, `Thunderbolt`, `Usb4`, `Nvme`, `Sata`, `SdMmc`, `Virtio`, `Spaces`, `Virtual`, `Unknown`), `is_removable_reader`, `port_path`, `provenance`.
2. **`PhysicalMediumNode`:** `medium_id`, `session_id`, `generation`, `hardware_ids` (`serial`, `wwn`, `eui64`, `media_uuid`, `pnp_instance_id`, `io_registry_entry_id`), `size_bytes`, `is_external`, `is_removable`, `is_read_only`, `is_virtual`, `identity_confidence`.
3. **`PartitionNode`:** `partition_id`, `parent_medium_id`, `index`, `offset_bytes`, `length_bytes`, `role` (`Data`, `EfiSystem`, `RootOs`, `Recovery`, `Msr`, `Boot`, `Swap`, `ApfsStore`, `LuksContainer`, `Unknown`).
4. **`MappingOrContainerNode`:** `mapping_id`, `kind` (`Direct`, `ApfsContainer`, `StorageSpacesPool`, `WindowsMultiExtent`, `Lvm`, `MdRaid`, `DmCrypt`, `Multipath`, `Loop`, `BindMount`, `Unknown`), `backing_ids`, `shared_allocation_pool`, `is_encrypted`, `backing_resolved`, `has_cycle`.
5. **`VolumeNode`:** `volume_id`, `canonical_guid_or_uuid`, `filesystem`, `size_bytes`, `free_bytes`, `is_read_only`, `extents: Vec<PhysicalExtent>`, `protected_roles`.
6. **`MountPointNode`:** `mount_id`, `volume_id`, `path`, `is_bind_or_reparse_alias`, `is_subvolume`, `writable`, `namespace_ambiguous`.

## Invariants

- **Fail-closed on unknown or cyclic edges:** Any `has_cycle`, `!backing_resolved`, `size_bytes == 0`, or duplicate primary key marks the subgraph `UnknownOrIncompleteTopology` and blocks S2.
- **Upward/downward protection propagation:** Any protected child (`/` / `windows_system_root` / `pagefile` / `swap` / `EFI` / `Recovery` / `Preboot` / `VM`) protects its entire `PhysicalMediumNode` and all sibling partitions/volumes.
- **Provenance on every edge:** Each edge records `ObservationSource` (`Sysfs`, `ProcMountinfo`, `ProcSwaps`, `Udev`, `DiskArbitration`, `IOKit`, `Win32Ioctl`, `StorageWmi`, `SyntheticFixture`) and `observed_generation`.

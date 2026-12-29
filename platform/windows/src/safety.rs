//! Windows safety observations derived from `WindowsTopology`.
//! Reports observational flags only; final policy decisions stay in `flashscope_core::policy`.

use crate::parser::{BusType, PartitionRole};
use crate::topology::{WindowsAnomaly, WindowsTopology};
use std::collections::{BTreeMap, BTreeSet};

/// Observational safety flags for a Windows volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WindowsSafetyFlag {
    WindowsSystemVolume,
    BootOrEfiPartition,
    RecoveryOrMsrPartition,
    ActivePagefileVolume,
    ProtectedSiblingPartition,
    MultipleExtentsOnDisk,
    MultiDiskSpanningVolume,
    StorageSpacesPool,
    VirtualDisk,
    BitLockerProtected,
    ReparsePointOrMountAlias,
    MultipleMountPaths,
    NoMountedVolume,
    ReadOnlyMediaOrVolume,
    AmbiguousIdentity,
    UnknownOrIncompleteTopology,
    InternalBusProtected,
    RescanRequired,
}

/// Safety classification summary for one resolved Windows volume.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeSafetyObservation {
    pub volume_guid: String,
    pub flags: Vec<WindowsSafetyFlag>,
    /// Preliminary topology observation only. Never authorizes a write.
    pub s2_eligible: bool,
}

/// Evaluate safety observations across all volumes in a `WindowsTopology`.
pub fn observe_safety(
    topology: &WindowsTopology,
    rescan_required: bool,
) -> BTreeMap<String, VolumeSafetyObservation> {
    let mut protected_disks: BTreeSet<u32> = BTreeSet::new();
    let mut volumes_per_disk: BTreeMap<u32, usize> = BTreeMap::new();

    for vol in topology.volumes.values() {
        for disk_num in &vol.backing_physical_disks {
            *volumes_per_disk.entry(*disk_num).or_default() += 1;
            if vol.is_windows_system_volume || vol.is_pagefile_volume {
                protected_disks.insert(*disk_num);
            }
        }
    }

    for (disk_num, parts) in &topology.partitions_by_disk {
        if parts.iter().any(|p| {
            matches!(
                p.role,
                PartitionRole::EfiSystem
                    | PartitionRole::Recovery
                    | PartitionRole::Msr
                    | PartitionRole::Boot
                    | PartitionRole::System
                    | PartitionRole::Unknown
            )
        }) {
            protected_disks.insert(*disk_num);
        }
    }

    let ambiguous_graph = topology.anomalies.iter().any(|a| {
        matches!(
            a,
            WindowsAnomaly::DuplicateDiskNumber(_)
                | WindowsAnomaly::DuplicateVolumeGuid(_)
                | WindowsAnomaly::DuplicateDriveLetter { .. }
                | WindowsAnomaly::UnresolvedSystemRoot(_)
                | WindowsAnomaly::UnresolvedPagefile(_)
                | WindowsAnomaly::ConflictingMountAlias { .. }
        )
    });

    let mut result = BTreeMap::new();

    for (guid, vol) in &topology.volumes {
        let mut flags = BTreeSet::new();

        if rescan_required {
            flags.insert(WindowsSafetyFlag::RescanRequired);
        }
        if ambiguous_graph || vol.has_unresolved_backing || vol.parsed.size_bytes == 0 {
            flags.insert(WindowsSafetyFlag::UnknownOrIncompleteTopology);
        }
        if vol.parsed.mount_paths.is_empty() {
            flags.insert(WindowsSafetyFlag::NoMountedVolume);
        }
        if vol.parsed.mount_paths.len() > 1 {
            flags.insert(WindowsSafetyFlag::MultipleMountPaths);
        }
        if vol.parsed.has_reparse_point || vol.has_conflicting_mount_alias {
            flags.insert(WindowsSafetyFlag::ReparsePointOrMountAlias);
        }
        if vol.parsed.is_read_only {
            flags.insert(WindowsSafetyFlag::ReadOnlyMediaOrVolume);
        }
        if vol.parsed.bitlocker_protected {
            flags.insert(WindowsSafetyFlag::BitLockerProtected);
        }
        if vol.is_windows_system_volume {
            flags.insert(WindowsSafetyFlag::WindowsSystemVolume);
        }
        if vol.is_pagefile_volume {
            flags.insert(WindowsSafetyFlag::ActivePagefileVolume);
        }
        if vol.multiple_extents_on_single_disk {
            flags.insert(WindowsSafetyFlag::MultipleExtentsOnDisk);
        }
        if vol.spans_multiple_disks {
            flags.insert(WindowsSafetyFlag::MultiDiskSpanningVolume);
        }
        if vol.uses_storage_spaces {
            flags.insert(WindowsSafetyFlag::StorageSpacesPool);
        }
        if vol.uses_virtual_disk {
            flags.insert(WindowsSafetyFlag::VirtualDisk);
        }

        for disk_num in &vol.backing_physical_disks {
            if let Some(disk) = topology.disks.get(disk_num) {
                if disk.raw.is_read_only {
                    flags.insert(WindowsSafetyFlag::ReadOnlyMediaOrVolume);
                }
                if disk.raw.size_bytes == 0 {
                    flags.insert(WindowsSafetyFlag::UnknownOrIncompleteTopology);
                }
                if !matches!(disk.bus, BusType::Usb | BusType::Sd | BusType::Mmc)
                    && !disk.raw.is_removable
                {
                    flags.insert(WindowsSafetyFlag::InternalBusProtected);
                }
                let missing_id = disk
                    .raw
                    .serial_number
                    .as_deref()
                    .is_none_or(|s| s.trim().is_empty())
                    && disk
                        .raw
                        .unique_id
                        .as_deref()
                        .is_none_or(|s| s.trim().is_empty());
                let dup_serial = disk
                    .raw
                    .serial_number
                    .as_deref()
                    .is_some_and(|s| topology.duplicate_serials.contains(s.trim()));
                if missing_id || dup_serial {
                    flags.insert(WindowsSafetyFlag::AmbiguousIdentity);
                }
            } else {
                flags.insert(WindowsSafetyFlag::UnknownOrIncompleteTopology);
            }

            if protected_disks.contains(disk_num)
                && !flags.contains(&WindowsSafetyFlag::WindowsSystemVolume)
                && !flags.contains(&WindowsSafetyFlag::ActivePagefileVolume)
            {
                flags.insert(WindowsSafetyFlag::ProtectedSiblingPartition);
            }

            if volumes_per_disk.get(disk_num).copied().unwrap_or(0) > 1
                || topology
                    .partitions_by_disk
                    .get(disk_num)
                    .is_some_and(|p| p.len() > 1)
            {
                flags.insert(WindowsSafetyFlag::ProtectedSiblingPartition);
            }

            if let Some(parts) = topology.partitions_by_disk.get(disk_num) {
                if parts
                    .iter()
                    .any(|p| matches!(p.role, PartitionRole::EfiSystem | PartitionRole::Boot))
                {
                    flags.insert(WindowsSafetyFlag::BootOrEfiPartition);
                }
                if parts
                    .iter()
                    .any(|p| matches!(p.role, PartitionRole::Recovery | PartitionRole::Msr))
                {
                    flags.insert(WindowsSafetyFlag::RecoveryOrMsrPartition);
                }
            }
        }

        let flag_list: Vec<WindowsSafetyFlag> = flags.into_iter().collect();
        let s2_eligible = flag_list.is_empty() && vol.backing_physical_disks.len() == 1;

        result.insert(
            guid.clone(),
            VolumeSafetyObservation {
                volume_guid: guid.clone(),
                flags: flag_list,
                s2_eligible,
            },
        );
    }

    result
}

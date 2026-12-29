//! macOS safety observations derived from `MacOsTopology`.
//! Never infers S2 eligibility from `!is_internal` alone.

use crate::parser::{ApfsRole, MacOsProtocol, SmartAvailability};
use crate::topology::{MacOsAnomaly, MacOsTopology};
use std::collections::{BTreeMap, BTreeSet};

/// Observational safety flags for a macOS target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MacOsSafetyFlag {
    ActiveSystemVolume,
    DataVolume,
    PrebootOrRecoveryOrVmVolume,
    EfiPartition,
    ExternalBootDisk,
    FileVaultOrEncryptedStorage,
    SharedApfsContainer,
    FusionOrMultiStoreContainer,
    DiskImageBacking,
    ReadOnlyMediaOrVolume,
    ProtectedSiblingPartition,
    InternalBusProtected,
    AmbiguousIdentity,
    UnknownOrIncompleteTopology,
    CyclicTopology,
    NoMountedVolume,
    RescanRequired,
}

/// Safety classification summary for one resolved macOS target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsSafetyObservation {
    pub bsd_name: String,
    pub flags: Vec<MacOsSafetyFlag>,
    pub smart_availability: SmartAvailability,
    /// Preliminary topology observation only. Never authorizes a write.
    pub s2_eligible: bool,
}

/// Evaluate safety observations across all targets in `MacOsTopology`.
pub fn observe_safety(
    topology: &MacOsTopology,
    rescan_required: bool,
) -> BTreeMap<String, MacOsSafetyObservation> {
    // Identify physical disks hosting any boot/system/recovery/data OS role.
    let mut boot_disks: BTreeSet<String> = BTreeSet::new();
    let mut children_per_disk: BTreeMap<String, usize> = BTreeMap::new();

    for target in topology.targets.values() {
        for whole in &target.backing_physical_disks {
            *children_per_disk.entry(whole.clone()).or_default() += 1;
        }
        let is_os_mount = target.mount_point.as_deref().is_some_and(|mp| {
            mp == "/"
                || mp.starts_with("/System/Volumes/")
                || mp == "/private/var/vm"
        });
        let has_os_role = target.apfs_roles.iter().any(|r| {
            matches!(
                r,
                ApfsRole::System
                    | ApfsRole::Data
                    | ApfsRole::Preboot
                    | ApfsRole::Recovery
                    | ApfsRole::Vm
            )
        });
        let is_efi = topology
            .disks
            .get(&target.bsd_name)
            .is_some_and(|d| d.raw.is_efi_partition);

        if is_os_mount || has_os_role || is_efi {
            for whole in &target.backing_physical_disks {
                boot_disks.insert(whole.clone());
            }
        }
    }

    for disk in topology.disks.values() {
        if disk.raw.is_efi_partition
            && let Some(parent) = &disk.raw.parent_bsd_name
        {
            boot_disks.insert(parent.clone());
        }
    }

    let ambiguous_graph = topology.anomalies.iter().any(|a| {
        matches!(
            a,
            MacOsAnomaly::DuplicateBsdName(_)
                | MacOsAnomaly::DuplicateRegistryId(_)
                | MacOsAnomaly::DuplicateVolumeUuid(_)
                | MacOsAnomaly::ConflictingMountPoint { .. }
        )
    });

    let mut result = BTreeMap::new();

    for (bsd, target) in &topology.targets {
        let mut flags = BTreeSet::new();

        if rescan_required {
            flags.insert(MacOsSafetyFlag::RescanRequired);
        }
        if target.has_cycle {
            flags.insert(MacOsSafetyFlag::CyclicTopology);
        }
        if ambiguous_graph
            || target.has_unresolved_backing
            || target.backing_physical_disks.is_empty()
            || target.size_bytes == 0
        {
            flags.insert(MacOsSafetyFlag::UnknownOrIncompleteTopology);
        }
        if target.mount_point.is_none() {
            flags.insert(MacOsSafetyFlag::NoMountedVolume);
        }
        if !target.writable {
            flags.insert(MacOsSafetyFlag::ReadOnlyMediaOrVolume);
        }
        if target.is_disk_image || target.protocol == MacOsProtocol::DiskImage {
            flags.insert(MacOsSafetyFlag::DiskImageBacking);
        }
        if target.is_internal
            || matches!(
                target.protocol,
                MacOsProtocol::AppleFabric | MacOsProtocol::Pci
            )
        {
            flags.insert(MacOsSafetyFlag::InternalBusProtected);
        }
        if target.apfs_encrypted || target.apfs_filevault {
            flags.insert(MacOsSafetyFlag::FileVaultOrEncryptedStorage);
        }
        if target.container_volume_count > 1 || target.container_has_snapshots {
            flags.insert(MacOsSafetyFlag::SharedApfsContainer);
        }
        if target.container_store_count > 1 {
            flags.insert(MacOsSafetyFlag::FusionOrMultiStoreContainer);
        }

        if target.mount_point.as_deref() == Some("/")
            || target.apfs_roles.contains(&ApfsRole::System)
        {
            flags.insert(MacOsSafetyFlag::ActiveSystemVolume);
        }
        if target.mount_point.as_deref() == Some("/System/Volumes/Data")
            || target.apfs_roles.contains(&ApfsRole::Data)
        {
            flags.insert(MacOsSafetyFlag::DataVolume);
        }
        if target.apfs_roles.iter().any(|r| {
            matches!(
                r,
                ApfsRole::Preboot | ApfsRole::Recovery | ApfsRole::Vm | ApfsRole::Snapshot
            )
        }) {
            flags.insert(MacOsSafetyFlag::PrebootOrRecoveryOrVmVolume);
        }
        if topology
            .disks
            .get(bsd)
            .is_some_and(|d| d.raw.is_efi_partition)
        {
            flags.insert(MacOsSafetyFlag::EfiPartition);
        }

        for whole in &target.backing_physical_disks {
            if boot_disks.contains(whole) && !target.is_internal {
                flags.insert(MacOsSafetyFlag::ExternalBootDisk);
            }
            if boot_disks.contains(whole)
                && !flags.contains(&MacOsSafetyFlag::ActiveSystemVolume)
                && !flags.contains(&MacOsSafetyFlag::DataVolume)
            {
                flags.insert(MacOsSafetyFlag::ProtectedSiblingPartition);
            }
            if children_per_disk.get(whole).copied().unwrap_or(0) > 1 {
                flags.insert(MacOsSafetyFlag::ProtectedSiblingPartition);
            }
            if let Some(wd) = topology.disks.get(whole) {
                if !wd.raw.writable {
                    flags.insert(MacOsSafetyFlag::ReadOnlyMediaOrVolume);
                }
                if wd.raw.size_bytes == 0 {
                    flags.insert(MacOsSafetyFlag::UnknownOrIncompleteTopology);
                }
                let missing_id = wd
                    .raw
                    .serial_number
                    .as_deref()
                    .is_none_or(|s| s.trim().is_empty())
                    && wd
                        .raw
                        .media_uuid
                        .as_deref()
                        .is_none_or(|s| s.trim().is_empty());
                let dup_serial = wd
                    .raw
                    .serial_number
                    .as_deref()
                    .is_some_and(|s| topology.duplicate_serials.contains(s.trim()));
                if missing_id || dup_serial {
                    flags.insert(MacOsSafetyFlag::AmbiguousIdentity);
                }
            }
        }

        let flag_list: Vec<MacOsSafetyFlag> = flags.into_iter().collect();
        let s2_eligible = flag_list.is_empty() && target.backing_physical_disks.len() == 1;

        result.insert(
            bsd.clone(),
            MacOsSafetyObservation {
                bsd_name: bsd.clone(),
                flags: flag_list,
                smart_availability: target.smart_availability,
                s2_eligible,
            },
        );
    }

    result
}

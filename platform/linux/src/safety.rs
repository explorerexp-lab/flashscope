//! Linux safety observations derived from `LinuxTopology`.
//! Reports observational flags only; final policy decisions stay in `flashscope_core::policy`.

use crate::topology::{BusKind, DeviceKind, LinuxTopology, TopologyAnomaly};
use std::collections::{BTreeMap, BTreeSet};

/// Observational safety flags for a Linux block node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SafetyFlag {
    RootFilesystemBacking,
    BootOrEfiStorage,
    ActiveSwapDevice,
    ProtectedSiblingPartition,
    CompositeDevice,
    SharedAllocationPool,
    EncryptedMapping,
    BindMountAlias,
    MultipleMountPoints,
    MountNamespaceAmbiguity,
    AmbiguousIdentity,
    UnknownOrIncompleteTopology,
    CyclicOrMalformedTopology,
    ReadOnlyMedia,
    RescanRequired,
    NoMountedVolume,
    InternalBusProtected,
}

/// Safety classification summary for one resolved device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceSafetyObservation {
    pub kname: String,
    pub flags: Vec<SafetyFlag>,
    /// Preliminary topology observation only. Never authorizes a write.
    pub s2_eligible: bool,
}

/// Evaluate safety observations across all devices in a `LinuxTopology`.
pub fn observe_safety(topology: &LinuxTopology) -> BTreeMap<String, DeviceSafetyObservation> {
    // First pass: identify protected physical leaf disks (root, boot/EFI, active swap).
    let mut protected_leaves: BTreeSet<String> = BTreeSet::new();
    let mut leaf_children_count: BTreeMap<String, usize> = BTreeMap::new();

    for dev in topology.devices.values() {
        for leaf in &dev.leaf_physical_disks {
            if &dev.raw.kname != leaf {
                *leaf_children_count.entry(leaf.clone()).or_default() += 1;
            }
        }
        let is_root = dev.mounts.iter().any(|m| {
            matches!(
                m.entry.mount_point.as_str(),
                "/" | "/sysroot" | "/var" | "/usr"
            )
        });
        let is_boot = dev
            .mounts
            .iter()
            .any(|m| matches!(m.entry.mount_point.as_str(), "/boot" | "/boot/efi" | "/efi"));
        if is_root || is_boot || dev.is_swap_active {
            for leaf in &dev.leaf_physical_disks {
                protected_leaves.insert(leaf.clone());
            }
        }
    }

    // A non-unique device key can hide a protected mount on either parent.
    let ambiguous_graph = topology.anomalies.iter().any(|a| {
        matches!(
            a,
            TopologyAnomaly::DuplicateMajorMinor(_)
                | TopologyAnomaly::DuplicateName(_)
                | TopologyAnomaly::UnresolvedSwap
        )
    });
    let mut result = BTreeMap::new();

    for (kname, dev) in &topology.devices {
        let mut flags = BTreeSet::new();

        if ambiguous_graph || dev.raw.size_bytes == 0 {
            flags.insert(SafetyFlag::UnknownOrIncompleteTopology);
        }
        if dev.mounts.is_empty() {
            flags.insert(SafetyFlag::NoMountedVolume);
        }
        if dev.raw.read_only || dev.mounts.iter().any(|m| !m.entry.writable) {
            flags.insert(SafetyFlag::ReadOnlyMedia);
        }
        if dev.has_cycle {
            flags.insert(SafetyFlag::CyclicOrMalformedTopology);
        }
        if dev.has_unresolved_backing || dev.leaf_physical_disks.is_empty() {
            flags.insert(SafetyFlag::UnknownOrIncompleteTopology);
        }

        match dev.kind {
            DeviceKind::Lvm | DeviceKind::MdRaid => {
                flags.insert(SafetyFlag::CompositeDevice);
                flags.insert(SafetyFlag::SharedAllocationPool);
            }
            DeviceKind::DmCrypt => {
                flags.insert(SafetyFlag::CompositeDevice);
                flags.insert(SafetyFlag::EncryptedMapping);
            }
            DeviceKind::Multipath | DeviceKind::Loop | DeviceKind::UnknownComposite => {
                flags.insert(SafetyFlag::CompositeDevice);
            }
            DeviceKind::PhysicalDisk(bus) => {
                if !matches!(bus, BusKind::Usb | BusKind::MmcSd) && !dev.raw.removable {
                    flags.insert(SafetyFlag::InternalBusProtected);
                }
            }
            DeviceKind::Partition => {
                if let Some(leaf) = dev.leaf_physical_disks.first()
                    && let Some(leaf_dev) = topology.devices.get(leaf)
                    && matches!(
                        leaf_dev.kind,
                        DeviceKind::PhysicalDisk(b)
                            if !matches!(b, BusKind::Usb | BusKind::MmcSd) && !leaf_dev.raw.removable
                    )
                {
                    flags.insert(SafetyFlag::InternalBusProtected);
                }
            }
        }

        if dev.leaf_physical_disks.len() > 1 {
            flags.insert(SafetyFlag::CompositeDevice);
        }

        if dev.mounts.iter().any(|m| {
            matches!(
                m.entry.mount_point.as_str(),
                "/" | "/sysroot" | "/var" | "/usr"
            )
        }) {
            flags.insert(SafetyFlag::RootFilesystemBacking);
        }
        if dev
            .mounts
            .iter()
            .any(|m| matches!(m.entry.mount_point.as_str(), "/boot" | "/boot/efi" | "/efi"))
        {
            flags.insert(SafetyFlag::BootOrEfiStorage);
        }
        if dev.is_swap_active {
            flags.insert(SafetyFlag::ActiveSwapDevice);
        }

        if dev.mounts.iter().any(|m| m.is_bind_mount_alias) {
            flags.insert(SafetyFlag::BindMountAlias);
        }
        if dev.mounts.len() > 1 {
            flags.insert(SafetyFlag::MultipleMountPoints);
        }
        if dev.mounts.iter().any(|m| m.shares_mount_point) {
            flags.insert(SafetyFlag::MountNamespaceAmbiguity);
        }
        if dev.mounts.iter().any(|m| m.entry.fs_type == "btrfs") {
            flags.insert(SafetyFlag::SharedAllocationPool);
        }

        for leaf in &dev.leaf_physical_disks {
            if protected_leaves.contains(leaf)
                && !flags.contains(&SafetyFlag::RootFilesystemBacking)
                && !flags.contains(&SafetyFlag::BootOrEfiStorage)
                && !flags.contains(&SafetyFlag::ActiveSwapDevice)
            {
                flags.insert(SafetyFlag::ProtectedSiblingPartition);
            }
            if leaf_children_count.get(leaf).copied().unwrap_or(0) > 1 {
                flags.insert(SafetyFlag::ProtectedSiblingPartition);
            }
            if let Some(leaf_dev) = topology.devices.get(leaf) {
                if leaf_dev.raw.read_only {
                    flags.insert(SafetyFlag::ReadOnlyMedia);
                }
                if leaf_dev.raw.size_bytes == 0 || !leaf_dev.raw.holders.is_empty() {
                    flags.insert(SafetyFlag::UnknownOrIncompleteTopology);
                }
                let missing_id = leaf_dev
                    .raw
                    .serial
                    .as_deref()
                    .is_none_or(|v| v.trim().is_empty())
                    && leaf_dev
                        .raw
                        .wwn
                        .as_deref()
                        .is_none_or(|v| v.trim().is_empty());
                let dup_serial = leaf_dev
                    .raw
                    .serial
                    .as_deref()
                    .is_some_and(|s| topology.duplicate_serials.contains(s.trim()));
                if missing_id || dup_serial {
                    flags.insert(SafetyFlag::AmbiguousIdentity);
                }
            }
        }

        let flag_list: Vec<SafetyFlag> = flags.into_iter().collect();
        let s2_eligible = flag_list.is_empty() && dev.leaf_physical_disks.len() == 1;

        result.insert(
            kname.clone(),
            DeviceSafetyObservation {
                kname: kname.clone(),
                flags: flag_list,
                s2_eligible,
            },
        );
    }

    result
}

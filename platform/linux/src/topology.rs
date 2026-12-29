//! Linux storage topology resolution from parsed `sysfs`, `mountinfo`, and `swaps` records.

use crate::parser::{DmKind, MajorMinor, MountEntry, ParsedBlockDevice, SwapEntry};
use std::collections::{BTreeMap, BTreeSet};

/// Bus classification for physical disks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusKind {
    Usb,
    Nvme,
    Sata,
    MmcSd,
    Virtio,
    Unknown,
}

/// Resolved Linux block device role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    PhysicalDisk(BusKind),
    Partition,
    Loop,
    Lvm,
    DmCrypt,
    MdRaid,
    Multipath,
    UnknownComposite,
}

/// Structural anomalies detected during graph resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TopologyAnomaly {
    CyclicGraph(String),
    UnresolvedBacking {
        node: String,
        missing_parent: String,
    },
    DuplicateMajorMinor(MajorMinor),
    DuplicateName(String),
    UnresolvedSwap,
    DuplicateSerial {
        serial: String,
        nodes: Vec<String>,
    },
    MountNamespaceAmbiguity {
        mount_point: String,
        count: usize,
    },
}

/// Mount classification derived from full mount-graph correlation (never field 4 alone).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedMount {
    pub entry: MountEntry,
    pub block_kname: Option<String>,
    pub is_bind_mount_alias: bool,
    pub is_subvolume_mount: bool,
    pub shares_mount_point: bool,
}

/// Resolved block node with leaf physical disk ancestry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedDevice {
    pub raw: ParsedBlockDevice,
    pub kind: DeviceKind,
    pub leaf_physical_disks: Vec<String>,
    pub has_unresolved_backing: bool,
    pub has_cycle: bool,
    pub is_swap_active: bool,
    pub mounts: Vec<ResolvedMount>,
}

/// Complete deterministic Linux topology graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinuxTopology {
    pub devices: BTreeMap<String, ResolvedDevice>,
    pub mounts: Vec<ResolvedMount>,
    pub anomalies: Vec<TopologyAnomaly>,
    pub duplicate_serials: BTreeSet<String>,
}

fn classify_bus(raw: &ParsedBlockDevice) -> BusKind {
    let bus = raw
        .bus
        .as_deref()
        .or_else(|| raw.uevent_props.get("ID_BUS").map(String::as_str));
    match bus.map(str::to_ascii_lowercase).as_deref() {
        Some("usb") => BusKind::Usb,
        Some("nvme") | Some("pci") if raw.kname.starts_with("nvme") => BusKind::Nvme,
        Some("nvme") => BusKind::Nvme,
        Some("ata") | Some("sata") | Some("scsi") => BusKind::Sata,
        Some("mmc") | Some("sd") => BusKind::MmcSd,
        Some("virtio") => BusKind::Virtio,
        _ => {
            if raw.kname.starts_with("nvme") {
                BusKind::Nvme
            } else if raw.kname.starts_with("mmcblk") {
                BusKind::MmcSd
            } else if raw.kname.starts_with("vd") {
                BusKind::Virtio
            } else {
                BusKind::Unknown
            }
        }
    }
}

fn classify_kind(raw: &ParsedBlockDevice) -> DeviceKind {
    if raw.kname.starts_with("loop") {
        return DeviceKind::Loop;
    }
    if raw.md_level.is_some() || raw.kname.starts_with("md") {
        return DeviceKind::MdRaid;
    }
    match raw.dm_kind {
        DmKind::Lvm => return DeviceKind::Lvm,
        DmKind::CryptLuks => return DeviceKind::DmCrypt,
        DmKind::Multipath => return DeviceKind::Multipath,
        DmKind::Other => return DeviceKind::UnknownComposite,
        DmKind::None => {}
    }
    if raw.partition_parent.is_some() || raw.partition_index.is_some() {
        return DeviceKind::Partition;
    }
    if !raw.slaves.is_empty() {
        return DeviceKind::UnknownComposite;
    }
    DeviceKind::PhysicalDisk(classify_bus(raw))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitState {
    Visiting,
    Visited,
}

fn resolve_leaves(
    kname: &str,
    by_name: &BTreeMap<String, ParsedBlockDevice>,
    kinds: &BTreeMap<String, DeviceKind>,
    visiting: &mut BTreeMap<String, VisitState>,
    anomalies: &mut Vec<TopologyAnomaly>,
) -> (BTreeSet<String>, bool, bool) {
    if visiting.get(kname) == Some(&VisitState::Visiting) {
        anomalies.push(TopologyAnomaly::CyclicGraph(kname.to_string()));
        return (BTreeSet::new(), false, true);
    }

    visiting.insert(kname.to_string(), VisitState::Visiting);
    let mut leaves = BTreeSet::new();
    let mut unresolved = false;
    let mut cyclic = false;

    if let Some(dev) = by_name.get(kname) {
        let mut parents: Vec<&str> = Vec::new();
        if let Some(p) = &dev.partition_parent {
            parents.push(p.as_str());
        }
        for s in &dev.slaves {
            parents.push(s.as_str());
        }

        if parents.is_empty() {
            if matches!(kinds.get(kname), Some(DeviceKind::PhysicalDisk(_))) {
                leaves.insert(kname.to_string());
            } else {
                // Composite/loop/partition node with no backing parent is unresolved.
                unresolved = true;
            }
        } else {
            for parent in parents {
                if !by_name.contains_key(parent) {
                    unresolved = true;
                    anomalies.push(TopologyAnomaly::UnresolvedBacking {
                        node: kname.to_string(),
                        missing_parent: parent.to_string(),
                    });
                    continue;
                }
                let (p_leaves, p_unres, p_cyc) =
                    resolve_leaves(parent, by_name, kinds, visiting, anomalies);
                leaves.extend(p_leaves);
                unresolved |= p_unres;
                cyclic |= p_cyc;
            }
        }
    } else {
        unresolved = true;
    }

    visiting.insert(kname.to_string(), VisitState::Visited);
    (leaves, unresolved, cyclic)
}

/// Resolve parsed Linux metadata into a deterministic topology graph.
pub fn resolve_topology(
    blocks: &[ParsedBlockDevice],
    mounts: &[MountEntry],
    swaps: &[SwapEntry],
) -> LinuxTopology {
    let mut by_name = BTreeMap::new();
    let mut by_dev: BTreeMap<MajorMinor, String> = BTreeMap::new();
    let mut kinds = BTreeMap::new();
    let mut anomalies = Vec::new();

    for b in blocks {
        if by_dev.insert(b.dev, b.kname.clone()).is_some() {
            anomalies.push(TopologyAnomaly::DuplicateMajorMinor(b.dev));
        }
        kinds.insert(b.kname.clone(), classify_kind(b));
        if by_name.insert(b.kname.clone(), b.clone()).is_some() {
            anomalies.push(TopologyAnomaly::DuplicateName(b.kname.clone()));
        }
    }

    // Detect duplicate serial numbers across distinct physical disks.
    let mut serial_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (kname, dev) in &by_name {
        if matches!(kinds.get(kname), Some(DeviceKind::PhysicalDisk(_)))
            && let Some(serial) = &dev.serial
            && !serial.trim().is_empty()
        {
            serial_map
                .entry(serial.trim().to_string())
                .or_default()
                .push(kname.clone());
        }
    }
    let mut duplicate_serials = BTreeSet::new();
    for (serial, nodes) in serial_map {
        if nodes.len() > 1 {
            duplicate_serials.insert(serial.clone());
            anomalies.push(TopologyAnomaly::DuplicateSerial { serial, nodes });
        }
    }

    // Correlate mounts across the full mount table (never treat field 4 alone as bind mount).
    let mut mounts_by_dev: BTreeMap<MajorMinor, Vec<&MountEntry>> = BTreeMap::new();
    let mut mount_point_counts: BTreeMap<String, usize> = BTreeMap::new();
    for m in mounts {
        mounts_by_dev.entry(m.dev).or_default().push(m);
        *mount_point_counts.entry(m.mount_point.clone()).or_default() += 1;
    }
    for (mp, count) in &mount_point_counts {
        if *count > 1 {
            anomalies.push(TopologyAnomaly::MountNamespaceAmbiguity {
                mount_point: mp.clone(),
                count: *count,
            });
        }
    }

    let mut resolved_mounts = Vec::with_capacity(mounts.len());
    for m in mounts {
        let same_dev = mounts_by_dev.get(&m.dev).map_or(0, Vec::len);
        let shares_mount_point = mount_point_counts.get(&m.mount_point).copied().unwrap_or(0) > 1;
        let is_btrfs_subvol = m.fs_type == "btrfs" && m.root != "/" && same_dev == 1;
        // Confirmed bind/alias: same backing major:minor mounted multiple times,
        // or non-root mount on a non-subvolume filesystem that also has another root or alias.
        let is_bind_mount_alias =
            same_dev > 1 || (m.root != "/" && !is_btrfs_subvol && m.fs_type != "btrfs");

        let block_kname = by_dev.get(&m.dev).cloned().or_else(|| {
            m.mount_source
                .strip_prefix("/dev/")
                .and_then(|name| by_name.contains_key(name).then(|| name.to_string()))
        });

        resolved_mounts.push(ResolvedMount {
            entry: m.clone(),
            block_kname,
            is_bind_mount_alias,
            is_subvolume_mount: is_btrfs_subvol,
            shares_mount_point,
        });
    }

    let mut swap_filenames: BTreeSet<&str> = swaps.iter().map(|s| s.filename.as_str()).collect();
    let mut devices = BTreeMap::new();

    for (kname, raw) in &by_name {
        let mut visiting = BTreeMap::new();
        let (leaves, has_unresolved_backing, has_cycle) =
            resolve_leaves(kname, &by_name, &kinds, &mut visiting, &mut anomalies);

        let dev_path = format!("/dev/{kname}");
        let dm_path = raw
            .dm_name
            .as_ref()
            .map(|n| format!("/dev/mapper/{n}"))
            .unwrap_or_default();
        let is_swap_active = swap_filenames.remove(dev_path.as_str());
        let mapper_swap = !dm_path.is_empty() && swap_filenames.remove(dm_path.as_str());
        let is_swap_active = is_swap_active || mapper_swap;

        let dev_mounts: Vec<ResolvedMount> = resolved_mounts
            .iter()
            .filter(|rm| rm.block_kname.as_deref() == Some(kname.as_str()))
            .cloned()
            .collect();

        devices.insert(
            kname.clone(),
            ResolvedDevice {
                raw: raw.clone(),
                kind: kinds[kname],
                leaf_physical_disks: leaves.into_iter().collect(),
                has_unresolved_backing,
                has_cycle,
                is_swap_active,
                mounts: dev_mounts,
            },
        );
    }

    if !swap_filenames.is_empty() {
        anomalies.push(TopologyAnomaly::UnresolvedSwap);
    }
    LinuxTopology {
        devices,
        mounts: resolved_mounts,
        anomalies,
        duplicate_serials,
    }
}

//! macOS storage topology resolution from validated Disk Arbitration, IOKit, and APFS records.

use crate::parser::{
    ApfsRole, MacOsProtocol, ParsedApfsVolume, ParsedMacOsDisk, ParsedMacOsSnapshot,
    SmartAvailability,
};
use std::collections::{BTreeMap, BTreeSet};

/// Structural anomalies detected during macOS topology resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MacOsAnomaly {
    DuplicateBsdName(String),
    DuplicateRegistryId(u64),
    DuplicateVolumeUuid(String),
    DuplicateSerial { serial: String, bsds: Vec<String> },
    CyclicParent(String),
    UnresolvedParent { bsd_name: String, parent: String },
    UnresolvedApfsStore(String),
    UnresolvedApfsContainer(String),
    ConflictingMountPoint { mount_point: String, count: usize },
}

/// Resolved macOS target volume (either APFS volume or direct HFS+/exFAT/FAT32 partition/whole disk).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedMacOsTarget {
    pub bsd_name: String,
    pub is_apfs_volume: bool,
    pub apfs_container_bsd: Option<String>,
    pub apfs_roles: Vec<ApfsRole>,
    pub apfs_encrypted: bool,
    pub apfs_filevault: bool,
    pub container_volume_count: usize,
    pub container_store_count: usize,
    pub container_has_snapshots: bool,
    pub backing_physical_disks: Vec<String>,
    pub has_unresolved_backing: bool,
    pub has_cycle: bool,
    pub is_internal: bool,
    pub is_disk_image: bool,
    pub protocol: MacOsProtocol,
    pub smart_availability: SmartAvailability,
    pub writable: bool,
    pub size_bytes: u64,
    pub mount_point: Option<String>,
    pub has_conflicting_mount: bool,
}

/// Complete deterministic macOS storage topology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsTopology {
    pub disks: BTreeMap<String, ParsedMacOsDisk>,
    pub apfs_volumes: BTreeMap<String, ParsedApfsVolume>,
    pub targets: BTreeMap<String, ResolvedMacOsTarget>,
    pub duplicate_serials: BTreeSet<String>,
    pub anomalies: Vec<MacOsAnomaly>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Visit {
    Visiting,
    Visited,
}

fn resolve_whole_disk(
    bsd: &str,
    disks: &BTreeMap<String, ParsedMacOsDisk>,
    visiting: &mut BTreeMap<String, Visit>,
    anomalies: &mut Vec<MacOsAnomaly>,
) -> (Option<String>, bool, bool) {
    if visiting.get(bsd) == Some(&Visit::Visiting) {
        anomalies.push(MacOsAnomaly::CyclicParent(bsd.to_string()));
        return (None, false, true);
    }
    visiting.insert(bsd.to_string(), Visit::Visiting);
    let mut out = (None, true, false);
    if let Some(d) = disks.get(bsd) {
        if d.raw.media_whole && d.raw.parent_bsd_name.is_none() {
            out = (Some(bsd.to_string()), false, false);
        } else if let Some(parent) = &d.raw.parent_bsd_name {
            if disks.contains_key(parent) {
                out = resolve_whole_disk(parent, disks, visiting, anomalies);
            } else {
                anomalies.push(MacOsAnomaly::UnresolvedParent {
                    bsd_name: bsd.to_string(),
                    parent: parent.clone(),
                });
                out = (None, true, false);
            }
        } else {
            out = (Some(bsd.to_string()), false, false);
        }
    } else {
        anomalies.push(MacOsAnomaly::UnresolvedParent {
            bsd_name: bsd.to_string(),
            parent: bsd.to_string(),
        });
    }
    visiting.insert(bsd.to_string(), Visit::Visited);
    out
}

/// Resolve a validated macOS snapshot into `MacOsTopology`.
pub fn resolve_topology(snapshot: &ParsedMacOsSnapshot) -> MacOsTopology {
    let mut disks = BTreeMap::new();
    let mut anomalies = Vec::new();
    let mut reg_ids = BTreeSet::new();

    for d in &snapshot.disks {
        if disks.insert(d.raw.bsd_name.clone(), d.clone()).is_some() {
            anomalies.push(MacOsAnomaly::DuplicateBsdName(d.raw.bsd_name.clone()));
        }
        if d.raw.io_registry_entry_id != 0 && !reg_ids.insert(d.raw.io_registry_entry_id) {
            anomalies.push(MacOsAnomaly::DuplicateRegistryId(
                d.raw.io_registry_entry_id,
            ));
        }
    }

    let mut serial_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (bsd, d) in &disks {
        if d.raw.media_whole
            && let Some(serial) = &d.raw.serial_number
            && !serial.trim().is_empty()
        {
            serial_map
                .entry(serial.trim().to_string())
                .or_default()
                .push(bsd.clone());
        }
    }
    let mut duplicate_serials = BTreeSet::new();
    for (serial, bsds) in serial_map {
        if bsds.len() > 1 {
            duplicate_serials.insert(serial.clone());
            anomalies.push(MacOsAnomaly::DuplicateSerial { serial, bsds });
        }
    }

    let mut apfs_volumes = BTreeMap::new();
    let mut vol_uuids = BTreeSet::new();
    let mut vols_per_container: BTreeMap<String, usize> = BTreeMap::new();
    for v in &snapshot.apfs_volumes {
        if apfs_volumes
            .insert(v.raw.volume_bsd_name.clone(), v.clone())
            .is_some()
        {
            anomalies.push(MacOsAnomaly::DuplicateBsdName(
                v.raw.volume_bsd_name.clone(),
            ));
        }
        if !v.raw.volume_uuid.trim().is_empty()
            && !vol_uuids.insert(v.raw.volume_uuid.trim().to_ascii_lowercase())
        {
            anomalies.push(MacOsAnomaly::DuplicateVolumeUuid(v.raw.volume_uuid.clone()));
        }
        *vols_per_container
            .entry(v.raw.container_bsd_name.clone())
            .or_default() += 1;
    }

    // Track mount-point collisions across all disks and APFS volumes.
    let mut mount_counts: BTreeMap<String, usize> = BTreeMap::new();
    for d in disks.values() {
        if let Some(mp) = &d.raw.mount_point {
            *mount_counts.entry(mp.clone()).or_default() += 1;
        }
    }
    for v in apfs_volumes.values() {
        if let Some(mp) = &v.raw.mount_point {
            *mount_counts.entry(mp.clone()).or_default() += 1;
        }
    }
    for (mp, count) in &mount_counts {
        if *count > 1 {
            anomalies.push(MacOsAnomaly::ConflictingMountPoint {
                mount_point: mp.clone(),
                count: *count,
            });
        }
    }

    // Map APFS physical stores -> backing whole physical disks.
    let stores_by_name: BTreeMap<&str, &str> = snapshot
        .apfs_stores
        .iter()
        .map(|s| {
            (
                s.store_bsd_name.as_str(),
                s.backing_partition_bsd_name.as_str(),
            )
        })
        .collect();
    let containers_by_name: BTreeMap<&str, _> = snapshot
        .apfs_containers
        .iter()
        .map(|c| (c.container_bsd_name.as_str(), c))
        .collect();

    let mut targets = BTreeMap::new();

    // Resolve APFS volumes.
    for (vol_bsd, vol) in &apfs_volumes {
        let mut backing_disks = BTreeSet::new();
        let mut has_unresolved = false;
        let mut has_cycle = false;
        let mut is_internal = false;
        let mut is_disk_image = false;
        let mut protocol = MacOsProtocol::Unknown;
        let mut smart = SmartAvailability::Unknown;
        let mut store_count = 0usize;
        let mut has_snapshots = false;

        if let Some(container) = containers_by_name.get(vol.raw.container_bsd_name.as_str()) {
            store_count = container.physical_store_bsds.len();
            has_snapshots = container.has_local_snapshots;
            if store_count == 0 {
                has_unresolved = true;
            }
            for store_bsd in &container.physical_store_bsds {
                if let Some(part_bsd) = stores_by_name.get(store_bsd.as_str()) {
                    let mut visiting = BTreeMap::new();
                    let (whole, unres, cyc) =
                        resolve_whole_disk(part_bsd, &disks, &mut visiting, &mut anomalies);
                    has_unresolved |= unres;
                    has_cycle |= cyc;
                    if let Some(w) = whole
                        && let Some(wd) = disks.get(&w)
                    {
                        backing_disks.insert(w);
                        is_internal |= wd.raw.is_internal;
                        is_disk_image |= wd.raw.is_disk_image;
                        protocol = wd.protocol;
                        smart = wd.smart;
                    }
                } else {
                    has_unresolved = true;
                    anomalies.push(MacOsAnomaly::UnresolvedApfsStore(store_bsd.clone()));
                }
            }
        } else {
            has_unresolved = true;
            anomalies.push(MacOsAnomaly::UnresolvedApfsContainer(
                vol.raw.container_bsd_name.clone(),
            ));
        }

        let has_conflicting_mount = vol
            .raw
            .mount_point
            .as_ref()
            .is_some_and(|mp| mount_counts.get(mp).copied().unwrap_or(0) > 1);

        targets.insert(
            vol_bsd.clone(),
            ResolvedMacOsTarget {
                bsd_name: vol_bsd.clone(),
                is_apfs_volume: true,
                apfs_container_bsd: Some(vol.raw.container_bsd_name.clone()),
                apfs_roles: vol.roles.clone(),
                apfs_encrypted: vol.raw.encrypted,
                apfs_filevault: vol.raw.filevault,
                container_volume_count: vols_per_container
                    .get(&vol.raw.container_bsd_name)
                    .copied()
                    .unwrap_or(0),
                container_store_count: store_count,
                container_has_snapshots: has_snapshots,
                backing_physical_disks: backing_disks.into_iter().collect(),
                has_unresolved_backing: has_unresolved,
                has_cycle,
                is_internal,
                is_disk_image,
                protocol,
                smart_availability: smart,
                writable: vol.raw.writable,
                size_bytes: vol.raw.size_bytes,
                mount_point: vol.raw.mount_point.clone(),
                has_conflicting_mount,
            },
        );
    }

    // Resolve non-APFS partition/whole-disk targets.
    let store_partitions: BTreeSet<&str> = snapshot
        .apfs_stores
        .iter()
        .map(|s| s.backing_partition_bsd_name.as_str())
        .collect();

    for (bsd, disk) in &disks {
        if store_partitions.contains(bsd.as_str()) {
            continue;
        }
        // Skip whole disks that have child slices unless they are directly mounted.
        let has_children = disks
            .values()
            .any(|other| other.raw.parent_bsd_name.as_deref() == Some(bsd.as_str()));
        if disk.raw.media_whole && has_children && disk.raw.mount_point.is_none() {
            continue;
        }

        let mut visiting = BTreeMap::new();
        let (whole, unres, cyc) = resolve_whole_disk(bsd, &disks, &mut visiting, &mut anomalies);
        let mut backing = Vec::new();
        let mut is_internal = disk.raw.is_internal;
        let mut is_disk_image = disk.raw.is_disk_image;
        let mut protocol = disk.protocol;
        let mut smart = disk.smart;

        if let Some(w) = whole {
            if let Some(wd) = disks.get(&w) {
                is_internal |= wd.raw.is_internal;
                is_disk_image |= wd.raw.is_disk_image;
                protocol = wd.protocol;
                smart = wd.smart;
            }
            backing.push(w);
        }

        let has_conflicting_mount = disk
            .raw
            .mount_point
            .as_ref()
            .is_some_and(|mp| mount_counts.get(mp).copied().unwrap_or(0) > 1);

        targets.insert(
            bsd.clone(),
            ResolvedMacOsTarget {
                bsd_name: bsd.clone(),
                is_apfs_volume: false,
                apfs_container_bsd: None,
                apfs_roles: Vec::new(),
                apfs_encrypted: false,
                apfs_filevault: false,
                container_volume_count: 0,
                container_store_count: 0,
                container_has_snapshots: false,
                backing_physical_disks: backing,
                has_unresolved_backing: unres,
                has_cycle: cyc,
                is_internal,
                is_disk_image,
                protocol,
                smart_availability: smart,
                writable: disk.raw.writable,
                size_bytes: disk.raw.size_bytes,
                mount_point: disk.raw.mount_point.clone(),
                has_conflicting_mount,
            },
        );
    }

    MacOsTopology {
        disks,
        apfs_volumes,
        targets,
        duplicate_serials,
        anomalies,
    }
}

//! Windows storage topology resolution from validated synthetic metadata.

use crate::parser::{
    BusType, ParsedDisk, ParsedPartition, ParsedVolume, ParsedWindowsSnapshot, parse_drive_letter,
};
use std::collections::{BTreeMap, BTreeSet};

/// Structural anomalies detected during Windows topology resolution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowsAnomaly {
    DuplicateDiskNumber(u32),
    DuplicateVolumeGuid(String),
    DuplicateDriveLetter {
        letter: char,
        volumes: Vec<String>,
    },
    DuplicateSerial {
        serial: String,
        disks: Vec<u32>,
    },
    UnresolvedExtentDisk {
        volume_guid: String,
        disk_number: u32,
    },
    UnresolvedStoragePool {
        disk_number: u32,
        pool_id: Option<String>,
    },
    UnresolvedSystemRoot(String),
    UnresolvedPagefile(String),
    ConflictingMountAlias {
        mount_path: String,
        count: usize,
    },
    ExtentExceedsDiskSize {
        volume_guid: String,
        disk_number: u32,
        end_offset: u64,
        disk_size_bytes: u64,
    },
}

/// Resolved Windows volume with physical disk ancestry and dynamic OS-role bindings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedVolume {
    pub parsed: ParsedVolume,
    pub backing_physical_disks: Vec<u32>,
    pub extent_disk_numbers: Vec<u32>,
    pub multiple_extents_on_single_disk: bool,
    pub spans_multiple_disks: bool,
    pub uses_storage_spaces: bool,
    pub uses_virtual_disk: bool,
    pub has_unresolved_backing: bool,
    pub is_windows_system_volume: bool,
    pub is_pagefile_volume: bool,
    pub has_conflicting_mount_alias: bool,
}

/// Complete deterministic Windows storage topology.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsTopology {
    pub disks: BTreeMap<u32, ParsedDisk>,
    pub partitions_by_disk: BTreeMap<u32, Vec<ParsedPartition>>,
    pub volumes: BTreeMap<String, ResolvedVolume>,
    pub duplicate_serials: BTreeSet<String>,
    pub anomalies: Vec<WindowsAnomaly>,
}

fn normalize_win_path(p: &str) -> String {
    let mut s = p.trim().replace('/', "\\").to_ascii_lowercase();
    if !s.ends_with('\\') {
        s.push('\\');
    }
    s
}

fn path_matches_mount(target_path: &str, mount_path: &str) -> Option<usize> {
    let target = target_path.trim().replace('/', "\\").to_ascii_lowercase();
    let mount = normalize_win_path(mount_path);
    let target_with_slash = if target.ends_with('\\') {
        target.clone()
    } else {
        format!("{target}\\")
    };
    if target_with_slash.starts_with(&mount) {
        Some(mount.len())
    } else {
        None
    }
}

fn match_volume_for_path(path: &str, volumes: &[ParsedVolume]) -> Option<String> {
    let mut best: Option<(usize, String)> = None;
    for v in volumes {
        for mp in &v.mount_paths {
            if let Some(len) = path_matches_mount(path, mp)
                && best.as_ref().is_none_or(|(b_len, _)| len > *b_len)
            {
                best = Some((len, v.canonical_guid.clone()));
            }
        }
    }
    best.map(|(_, guid)| guid)
}

/// Resolve a validated Windows snapshot into `WindowsTopology`.
pub fn resolve_topology(snapshot: &ParsedWindowsSnapshot) -> WindowsTopology {
    let mut disks = BTreeMap::new();
    let mut anomalies = Vec::new();

    for d in &snapshot.disks {
        if disks.insert(d.raw.disk_number, d.clone()).is_some() {
            anomalies.push(WindowsAnomaly::DuplicateDiskNumber(d.raw.disk_number));
        }
    }

    let mut partitions_by_disk: BTreeMap<u32, Vec<ParsedPartition>> = BTreeMap::new();
    for p in &snapshot.partitions {
        partitions_by_disk
            .entry(p.disk_number)
            .or_default()
            .push(p.clone());
    }

    // Duplicate serials across physical disks.
    let mut serial_map: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for (num, d) in &disks {
        if let Some(serial) = &d.raw.serial_number
            && !serial.trim().is_empty()
        {
            serial_map
                .entry(serial.trim().to_string())
                .or_default()
                .push(*num);
        }
    }
    let mut duplicate_serials = BTreeSet::new();
    for (serial, nums) in serial_map {
        if nums.len() > 1 {
            duplicate_serials.insert(serial.clone());
            anomalies.push(WindowsAnomaly::DuplicateSerial {
                serial,
                disks: nums,
            });
        }
    }

    // Storage pools lookup.
    let pools: BTreeMap<&str, &[u32]> = snapshot
        .storage_pools
        .iter()
        .map(|p| (p.pool_id.as_str(), p.backing_disk_numbers.as_slice()))
        .collect();

    // Check duplicate volume GUIDs, drive letters, and mount path aliases.
    let mut seen_guids = BTreeSet::new();
    let mut letter_map: BTreeMap<char, Vec<String>> = BTreeMap::new();
    let mut mount_counts: BTreeMap<String, usize> = BTreeMap::new();

    for v in &snapshot.volumes {
        if !seen_guids.insert(v.canonical_guid.clone()) {
            anomalies.push(WindowsAnomaly::DuplicateVolumeGuid(
                v.canonical_guid.clone(),
            ));
        }
        for mp in &v.mount_paths {
            let norm = normalize_win_path(mp);
            *mount_counts.entry(norm).or_default() += 1;
            if let Ok(Some(letter)) = parse_drive_letter(mp)
                && mp.trim().len() <= 3
            {
                letter_map
                    .entry(letter)
                    .or_default()
                    .push(v.canonical_guid.clone());
            }
        }
    }

    for (letter, vols) in letter_map {
        if vols.len() > 1 {
            anomalies.push(WindowsAnomaly::DuplicateDriveLetter {
                letter,
                volumes: vols,
            });
        }
    }
    for (mp, count) in &mount_counts {
        if *count > 1 {
            anomalies.push(WindowsAnomaly::ConflictingMountAlias {
                mount_path: mp.clone(),
                count: *count,
            });
        }
    }

    // Dynamically resolve Windows installation volume (never assume C:) and pagefile volumes.
    let system_volume_guid =
        match_volume_for_path(&snapshot.windows_system_root, &snapshot.volumes);
    if system_volume_guid.is_none() {
        anomalies.push(WindowsAnomaly::UnresolvedSystemRoot(
            snapshot.windows_system_root.clone(),
        ));
    }

    let mut pagefile_guids = BTreeSet::new();
    for pf in &snapshot.pagefile_paths {
        if let Some(guid) = match_volume_for_path(pf, &snapshot.volumes) {
            pagefile_guids.insert(guid);
        } else {
            anomalies.push(WindowsAnomaly::UnresolvedPagefile(pf.clone()));
        }
    }

    let mut volumes = BTreeMap::new();
    for v in &snapshot.volumes {
        let mut extent_disks = BTreeSet::new();
        let mut backing_disks = BTreeSet::new();
        let mut has_unresolved_backing = v.extents.is_empty();
        let mut uses_storage_spaces = false;
        let mut uses_virtual_disk = false;

        for ext in &v.extents {
            extent_disks.insert(ext.disk_number);
            let Some(disk) = disks.get(&ext.disk_number) else {
                has_unresolved_backing = true;
                anomalies.push(WindowsAnomaly::UnresolvedExtentDisk {
                    volume_guid: v.canonical_guid.clone(),
                    disk_number: ext.disk_number,
                });
                continue;
            };

            if disk.raw.size_bytes > 0 && ext.end_offset > disk.raw.size_bytes {
                has_unresolved_backing = true;
                anomalies.push(WindowsAnomaly::ExtentExceedsDiskSize {
                    volume_guid: v.canonical_guid.clone(),
                    disk_number: ext.disk_number,
                    end_offset: ext.end_offset,
                    disk_size_bytes: disk.raw.size_bytes,
                });
            }

            if disk.bus == BusType::Virtual
                || disk.bus == BusType::FileBackedVirtual
                || disk.raw.is_virtual_disk
            {
                uses_virtual_disk = true;
            }

            if disk.bus == BusType::Spaces || disk.raw.is_storage_space_virtual {
                uses_storage_spaces = true;
                if let Some(pool_id) = &disk.raw.storage_pool_id
                    && let Some(members) = pools.get(pool_id.as_str())
                    && !members.is_empty()
                {
                    for member in *members {
                        if disks.contains_key(member) {
                            backing_disks.insert(*member);
                        } else {
                            has_unresolved_backing = true;
                        }
                    }
                } else {
                    has_unresolved_backing = true;
                    anomalies.push(WindowsAnomaly::UnresolvedStoragePool {
                        disk_number: ext.disk_number,
                        pool_id: disk.raw.storage_pool_id.clone(),
                    });
                }
            } else {
                backing_disks.insert(ext.disk_number);
            }
        }

        let multiple_extents_on_single_disk = v.extents.len() > 1 && extent_disks.len() == 1;
        let spans_multiple_disks = backing_disks.len() > 1;
        let has_conflicting_mount_alias = v.mount_paths.iter().any(|mp| {
            mount_counts
                .get(&normalize_win_path(mp))
                .copied()
                .unwrap_or(0)
                > 1
        });

        volumes.insert(
            v.canonical_guid.clone(),
            ResolvedVolume {
                parsed: v.clone(),
                backing_physical_disks: backing_disks.into_iter().collect(),
                extent_disk_numbers: extent_disks.into_iter().collect(),
                multiple_extents_on_single_disk,
                spans_multiple_disks,
                uses_storage_spaces,
                uses_virtual_disk,
                has_unresolved_backing,
                is_windows_system_volume: system_volume_guid.as_deref()
                    == Some(v.canonical_guid.as_str()),
                is_pagefile_volume: pagefile_guids.contains(&v.canonical_guid),
                has_conflicting_mount_alias,
            },
        );
    }

    WindowsTopology {
        disks,
        partitions_by_disk,
        volumes,
        duplicate_serials,
        anomalies,
    }
}

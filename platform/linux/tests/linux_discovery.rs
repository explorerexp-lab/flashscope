//! Deterministic offline tests for `flashscope-platform-linux` (`FS-007`).
//! Uses synthetic in-memory metadata exclusively; no live `/sys`, `/proc`, or device access.

use flashscope_platform_linux::discover_linux_topology;
use flashscope_platform_linux::events::{LinuxDeviceEvent, SessionTracker};
use flashscope_platform_linux::parser::{
    MajorMinor, ParseError, parse_major_minor, parse_mountinfo, parse_swaps, parse_sysfs_block,
    unescape_mount_field,
};
use flashscope_platform_linux::raw::{
    InMemoryMetadataSource, MetadataSource, RawLinuxSnapshot, RawSysfsBlock, SourceError,
};
use flashscope_platform_linux::safety::SafetyFlag;
use flashscope_platform_linux::topology::{DeviceKind, TopologyAnomaly};
use std::collections::BTreeMap;

fn usb_disk(kname: &str, dev: &str, serial: Option<&str>) -> RawSysfsBlock {
    RawSysfsBlock {
        kname: kname.to_string(),
        syspath: format!("/sys/devices/pci0000:00/usb1/{kname}"),
        dev: dev.to_string(),
        size_sectors: "125000000".to_string(),
        ro: "0".to_string(),
        removable: "1".to_string(),
        bus: Some("usb".to_string()),
        serial: serial.map(str::to_string),
        wwn: None,
        model: Some("SynthUSB".to_string()),
        vendor: Some("SynthVendor".to_string()),
        ..Default::default()
    }
}

#[test]
fn t01_eligible_usb_flash_drive_positive_control() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-USB-01")),
            RawSysfsBlock {
                kname: "sdb1".to_string(),
                syspath: "/sys/devices/pci0000:00/usb1/sdb/sdb1".to_string(),
                dev: "8:17".to_string(),
                size_sectors: "124990000".to_string(),
                ro: "0".to_string(),
                removable: "1".to_string(),
                partition_parent: Some("sdb".to_string()),
                partition_index: Some(1),
                ..Default::default()
            },
        ],
        mountinfo_text: "50 25 8:17 / /mnt/synth_usb rw,nosuid,nodev - exfat /dev/sdb1 rw"
            .to_string(),
        swaps_text: "Filename\tType\tSize\tUsed\tPriority\n".to_string(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    let obs = &out.safety["sdb1"];
    assert!(obs.s2_eligible);
    assert!(obs.flags.is_empty());
}

#[test]
fn t02_eligible_sd_card_positive_control() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![RawSysfsBlock {
            kname: "mmcblk0".to_string(),
            syspath: "/sys/devices/platform/mmc0/mmcblk0".to_string(),
            dev: "179:0".to_string(),
            size_sectors: "62500000".to_string(),
            ro: "0".to_string(),
            removable: "1".to_string(),
            bus: Some("mmc".to_string()),
            serial: Some("SYNTH-MMC-02".to_string()),
            ..Default::default()
        }],
        mountinfo_text: "51 25 179:0 / /mnt/synth_sd rw - vfat /dev/mmcblk0 rw".to_string(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety["mmcblk0"].s2_eligible);
}

#[test]
fn t03_internal_sata_ssd_protected() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![RawSysfsBlock {
            kname: "sda".to_string(),
            syspath: "/sys/devices/pci0000:00/ata1/sda".to_string(),
            dev: "8:0".to_string(),
            size_sectors: "1000000000".to_string(),
            ro: "0".to_string(),
            removable: "0".to_string(),
            bus: Some("sata".to_string()),
            serial: Some("SYNTH-SATA-03".to_string()),
            ..Default::default()
        }],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(!out.safety["sda"].s2_eligible);
    assert!(
        out.safety["sda"]
            .flags
            .contains(&SafetyFlag::InternalBusProtected)
    );
}

#[test]
fn t04_internal_nvme_root_and_efi_protected() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            RawSysfsBlock {
                kname: "nvme0n1".to_string(),
                dev: "259:0".to_string(),
                size_sectors: "1000000000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                bus: Some("nvme".to_string()),
                serial: Some("SYNTH-NVME-04".to_string()),
                ..Default::default()
            },
            RawSysfsBlock {
                kname: "nvme0n1p1".to_string(),
                dev: "259:1".to_string(),
                size_sectors: "1048576".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                partition_parent: Some("nvme0n1".to_string()),
                partition_index: Some(1),
                ..Default::default()
            },
            RawSysfsBlock {
                kname: "nvme0n1p2".to_string(),
                dev: "259:2".to_string(),
                size_sectors: "900000000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                partition_parent: Some("nvme0n1".to_string()),
                partition_index: Some(2),
                ..Default::default()
            },
        ],
        mountinfo_text: "20 1 259:2 / / rw - ext4 /dev/nvme0n1p2 rw\n21 20 259:1 / /boot/efi rw - vfat /dev/nvme0n1p1 rw".to_string(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["nvme0n1p1"]
            .flags
            .contains(&SafetyFlag::BootOrEfiStorage)
    );
    assert!(
        out.safety["nvme0n1p2"]
            .flags
            .contains(&SafetyFlag::RootFilesystemBacking)
    );
}

#[test]
fn t05_active_swap_partition_protected() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-SWAP-05")),
            RawSysfsBlock {
                kname: "sdb1".to_string(),
                dev: "8:17".to_string(),
                size_sectors: "8000000".to_string(),
                ro: "0".to_string(),
                removable: "1".to_string(),
                partition_parent: Some("sdb".to_string()),
                partition_index: Some(1),
                ..Default::default()
            },
            RawSysfsBlock {
                kname: "sdb2".to_string(),
                dev: "8:18".to_string(),
                size_sectors: "100000000".to_string(),
                ro: "0".to_string(),
                removable: "1".to_string(),
                partition_parent: Some("sdb".to_string()),
                partition_index: Some(2),
                ..Default::default()
            },
        ],
        mountinfo_text: String::new(),
        swaps_text: "Filename\tType\tSize\tUsed\tPriority\n/dev/sdb1\tpartition\t4000000\t0\t-2"
            .to_string(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["sdb1"]
            .flags
            .contains(&SafetyFlag::ActiveSwapDevice)
    );
    assert!(
        out.safety["sdb2"]
            .flags
            .contains(&SafetyFlag::ProtectedSiblingPartition)
    );
    assert!(!out.safety["sdb2"].s2_eligible);
}

#[test]
fn t06_lvm_composite_and_shared_pool() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-LVM-06")),
            RawSysfsBlock {
                kname: "dm-0".to_string(),
                dev: "253:0".to_string(),
                size_sectors: "50000000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                dm_uuid: Some("LVM-synthvg-lv0".to_string()),
                dm_name: Some("synthvg-lv0".to_string()),
                slaves: vec!["sdb".to_string()],
                ..Default::default()
            },
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert_eq!(out.topology.devices["dm-0"].kind, DeviceKind::Lvm);
    assert!(
        out.safety["dm-0"]
            .flags
            .contains(&SafetyFlag::CompositeDevice)
    );
    assert!(
        out.safety["dm-0"]
            .flags
            .contains(&SafetyFlag::SharedAllocationPool)
    );
}

#[test]
fn t07_md_raid_multiple_physical_leaves() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-MD-A")),
            usb_disk("sdc", "8:32", Some("SYNTH-MD-B")),
            RawSysfsBlock {
                kname: "md0".to_string(),
                dev: "9:0".to_string(),
                size_sectors: "100000000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                md_level: Some("raid1".to_string()),
                slaves: vec!["sdb".to_string(), "sdc".to_string()],
                ..Default::default()
            },
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert_eq!(out.topology.devices["md0"].kind, DeviceKind::MdRaid);
    assert_eq!(
        out.topology.devices["md0"].leaf_physical_disks,
        vec!["sdb".to_string(), "sdc".to_string()]
    );
    assert!(
        out.safety["md0"]
            .flags
            .contains(&SafetyFlag::CompositeDevice)
    );
}

#[test]
fn t08_dm_crypt_luks_encrypted_mapping() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-LUKS-08")),
            RawSysfsBlock {
                kname: "dm-1".to_string(),
                dev: "253:1".to_string(),
                size_sectors: "100000000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                dm_uuid: Some("CRYPT-LUKS2-0001".to_string()),
                dm_name: Some("synth_crypt".to_string()),
                slaves: vec!["sdb".to_string()],
                ..Default::default()
            },
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert_eq!(out.topology.devices["dm-1"].kind, DeviceKind::DmCrypt);
    assert!(
        out.safety["dm-1"]
            .flags
            .contains(&SafetyFlag::EncryptedMapping)
    );
}

#[test]
fn t09_multipath_storage_composite() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-MPATH-09")),
            usb_disk("sdc", "8:32", Some("SYNTH-MPATH-10")),
            RawSysfsBlock {
                kname: "dm-2".to_string(),
                dev: "253:2".to_string(),
                size_sectors: "100000000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                dm_uuid: Some("mpath-360000".to_string()),
                dm_name: Some("mpatha".to_string()),
                slaves: vec!["sdb".to_string(), "sdc".to_string()],
                ..Default::default()
            },
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert_eq!(out.topology.devices["dm-2"].kind, DeviceKind::Multipath);
    assert!(
        out.safety["dm-2"]
            .flags
            .contains(&SafetyFlag::CompositeDevice)
    );
}

#[test]
fn t10_loop_device_composite() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![RawSysfsBlock {
            kname: "loop0".to_string(),
            dev: "7:0".to_string(),
            size_sectors: "204800".to_string(),
            ro: "0".to_string(),
            removable: "0".to_string(),
            ..Default::default()
        }],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert_eq!(out.topology.devices["loop0"].kind, DeviceKind::Loop);
    assert!(
        out.safety["loop0"]
            .flags
            .contains(&SafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t11_btrfs_subvolume_not_misclassified_as_bind_mount() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![usb_disk("sdb", "8:16", Some("SYNTH-BTRFS-11"))],
        mountinfo_text: "60 25 8:16 /@data /mnt/synth_btrfs rw - btrfs /dev/sdb rw,subvol=/@data"
            .to_string(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.mounts[0].is_subvolume_mount);
    assert!(!out.topology.mounts[0].is_bind_mount_alias);
    assert!(
        !out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::BindMountAlias)
    );
    assert!(
        out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::SharedAllocationPool)
    );
}

#[test]
fn t12_true_bind_mount_alias_detected() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![usb_disk("sdb", "8:16", Some("SYNTH-BIND-12"))],
        mountinfo_text: "61 25 8:16 / /mnt/a rw - ext4 /dev/sdb rw\n62 25 8:16 /sub /mnt/b rw - ext4 /dev/sdb rw".to_string(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.mounts.iter().all(|m| m.is_bind_mount_alias));
    assert!(
        out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::BindMountAlias)
    );
    assert!(
        out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::MultipleMountPoints)
    );
}

#[test]
fn t13_mount_namespace_ambiguity_overlapping_mount_point() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-NS-A")),
            usb_disk("sdc", "8:32", Some("SYNTH-NS-B")),
        ],
        mountinfo_text: "70 25 8:16 / /mnt/shared rw - exfat /dev/sdb rw\n71 25 8:32 / /mnt/shared rw - exfat /dev/sdc rw".to_string(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.anomalies.iter().any(|a| matches!(
        a,
        TopologyAnomaly::MountNamespaceAmbiguity { mount_point, count }
            if mount_point == "/mnt/shared" && *count == 2
    )));
    assert!(
        out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::MountNamespaceAmbiguity)
    );
}

#[test]
fn t14_unresolved_backing_slave_missing() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![RawSysfsBlock {
            kname: "dm-9".to_string(),
            dev: "253:9".to_string(),
            size_sectors: "10000".to_string(),
            ro: "0".to_string(),
            removable: "0".to_string(),
            dm_uuid: Some("LVM-missing".to_string()),
            slaves: vec!["missing0".to_string()],
            ..Default::default()
        }],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.devices["dm-9"].has_unresolved_backing);
    assert!(
        out.safety["dm-9"]
            .flags
            .contains(&SafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t15_cyclic_slaves_graph_terminates_safely() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            RawSysfsBlock {
                kname: "dm-0".to_string(),
                dev: "253:0".to_string(),
                size_sectors: "1000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                dm_uuid: Some("LVM-a".to_string()),
                slaves: vec!["dm-1".to_string()],
                ..Default::default()
            },
            RawSysfsBlock {
                kname: "dm-1".to_string(),
                dev: "253:1".to_string(),
                size_sectors: "1000".to_string(),
                ro: "0".to_string(),
                removable: "0".to_string(),
                dm_uuid: Some("LVM-b".to_string()),
                slaves: vec!["dm-0".to_string()],
                ..Default::default()
            },
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.devices["dm-0"].has_cycle);
    assert!(
        out.safety["dm-0"]
            .flags
            .contains(&SafetyFlag::CyclicOrMalformedTopology)
    );
}

#[test]
fn t16_duplicate_serial_numbers_flagged() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-DUP")),
            usb_disk("sdc", "8:32", Some("SYNTH-DUP")),
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.duplicate_serials.contains("SYNTH-DUP"));
    assert!(
        out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::AmbiguousIdentity)
    );
    assert!(!out.safety["sdb"].s2_eligible);
}

#[test]
fn t17_missing_serial_and_wwn_flagged() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![usb_disk("sdb", "8:16", None)],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["sdb"]
            .flags
            .contains(&SafetyFlag::AmbiguousIdentity)
    );
    assert!(!out.safety["sdb"].s2_eligible);
}

#[test]
fn t18_duplicate_major_minor_anomaly() {
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("SYNTH-A")),
            usb_disk("sdc", "8:16", Some("SYNTH-B")),
        ],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: false,
    };
    let mut tracker = SessionTracker::new();
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .contains(&TopologyAnomaly::DuplicateMajorMinor(MajorMinor {
                major: 8,
                minor: 16
            }))
    );
}

#[test]
fn t19_malformed_major_minor_rejected() {
    for bad in ["8:", ":16", "abc:1", "99999999999999:1", "8_16", ""] {
        assert!(matches!(
            parse_major_minor(bad),
            Err(ParseError::InvalidMajorMinor(_))
        ));
    }
}

#[test]
fn t20_sector_byte_overflow_rejected() {
    let mut raw = usb_disk("sdb", "8:16", Some("SYNTH-OVF"));
    raw.size_sectors = u64::MAX.to_string();
    assert!(matches!(
        parse_sysfs_block(&raw),
        Err(ParseError::ByteOverflow(_))
    ));
}

#[test]
fn t21_malformed_mountinfo_line_rejected() {
    assert!(matches!(
        parse_mountinfo("20 1 8:16 / /mnt rw ext4 /dev/sdb rw"),
        Err(ParseError::MalformedMountinfoLine(1))
    ));
}

#[test]
fn t22_mountinfo_octal_unescaping() {
    assert_eq!(
        unescape_mount_field("/mnt/synth\\040drive"),
        "/mnt/synth drive"
    );
    let parsed =
        parse_mountinfo("50 25 8:16 / /mnt/synth\\040drive rw - exfat /dev/sdb rw").unwrap();
    assert_eq!(parsed[0].mount_point, "/mnt/synth drive");
}

#[test]
fn t23_malformed_swap_line_rejected() {
    assert!(matches!(
        parse_swaps("Filename\tType\tSize\tUsed\tPriority\n/dev/sdb1 partition"),
        Err(ParseError::MalformedSwapLine(2))
    ));
}

#[test]
fn t24_empty_kname_rejected() {
    let mut raw = usb_disk("  ", "8:16", Some("SYNTH-EMPTY"));
    raw.kname = "   ".to_string();
    assert_eq!(
        parse_sysfs_block(&raw),
        Err(ParseError::EmptyField("kname"))
    );
}

#[test]
fn t25_hotplug_attach_remove_and_path_reuse() {
    let mut tracker = SessionTracker::new();
    let gen0 = tracker.generation();
    tracker.apply_event(&LinuxDeviceEvent::Attached {
        kname: "sdb".to_string(),
        syspath: "/sys/bus/usb/1-1".to_string(),
        dev: MajorMinor {
            major: 8,
            minor: 16,
        },
        serial: Some("SYNTH-A".to_string()),
    });
    let first_id = tracker.sessions()["sdb"].session_id.clone();
    assert!(tracker.generation() > gen0);

    tracker.apply_event(&LinuxDeviceEvent::Removed {
        kname: "sdb".to_string(),
        syspath: "/sys/bus/usb/1-1".to_string(),
    });
    assert!(!tracker.sessions()["sdb"].valid);
    assert!(tracker.rescan_required());

    tracker.apply_event(&LinuxDeviceEvent::PathReused {
        kname: "sdb".to_string(),
        new_syspath: "/sys/bus/usb/1-2".to_string(),
        new_dev: MajorMinor {
            major: 8,
            minor: 32,
        },
    });
    assert_ne!(tracker.sessions()["sdb"].session_id, first_id);
    assert!(tracker.sessions()["sdb"].valid);
}

#[test]
fn t26_hotplug_media_replacement_in_reader() {
    let mut tracker = SessionTracker::new();
    tracker.apply_event(&LinuxDeviceEvent::Attached {
        kname: "sdb".to_string(),
        syspath: "/sys/bus/usb/reader0".to_string(),
        dev: MajorMinor {
            major: 8,
            minor: 16,
        },
        serial: Some("CARD-A".to_string()),
    });
    let old_sess = tracker.sessions()["sdb"].session_id.clone();
    tracker.apply_event(&LinuxDeviceEvent::MediaReplaced {
        kname: "sdb".to_string(),
        syspath: "/sys/bus/usb/reader0".to_string(),
        new_serial: Some("CARD-B".to_string()),
    });
    assert_ne!(tracker.sessions()["sdb"].session_id, old_sess);
    assert_eq!(tracker.sessions()["sdb"].serial.as_deref(), Some("CARD-B"));
    assert!(tracker.rescan_required());
}

#[test]
fn t27_events_lost_invalidates_all_sessions() {
    let mut tracker = SessionTracker::new();
    tracker.apply_event(&LinuxDeviceEvent::Attached {
        kname: "sdb".to_string(),
        syspath: "/sys/bus/usb/1-1".to_string(),
        dev: MajorMinor {
            major: 8,
            minor: 16,
        },
        serial: Some("SYNTH-A".to_string()),
    });
    let snap = RawLinuxSnapshot {
        sysfs_blocks: vec![usb_disk("sdb", "8:16", Some("SYNTH-A"))],
        mountinfo_text: String::new(),
        swaps_text: String::new(),
        events_lost: true,
    };
    let out = discover_linux_topology(&InMemoryMetadataSource::new(snap), &mut tracker).unwrap();
    assert!(out.rescan_required);
    assert!(!out.sessions["sdb"].valid);

    // Also verify MetadataSource error propagation
    struct FailingSource;
    impl MetadataSource for FailingSource {
        fn collect_snapshot(&self) -> Result<RawLinuxSnapshot, SourceError> {
            Err(SourceError {
                message: "simulated udev failure".to_string(),
            })
        }
    }
    assert!(discover_linux_topology(&FailingSource, &mut tracker).is_err());
    let _ = BTreeMap::<String, String>::new();
}

fn mounted_partition() -> RawLinuxSnapshot {
    RawLinuxSnapshot {
        sysfs_blocks: vec![
            usb_disk("sdb", "8:16", Some("test-parent")),
            RawSysfsBlock {
                partition_parent: Some("sdb".into()),
                partition_index: Some(1),
                ..usb_disk("sdb1", "8:17", None)
            },
        ],
        mountinfo_text: "50 25 8:17 / /mnt/demo rw - exfat /dev/sdb1 rw".into(),
        swaps_text: String::new(),
        events_lost: false,
    }
}

fn candidate(snap: RawLinuxSnapshot) -> bool {
    discover_linux_topology(
        &InMemoryMetadataSource::new(snap),
        &mut SessionTracker::new(),
    )
    .unwrap()
    .safety["sdb1"]
        .s2_eligible
}

#[test]
fn event_loss_blocks_an_otherwise_eligible_snapshot() {
    let mut snap = mounted_partition();
    assert!(candidate(snap.clone()));
    snap.events_lost = true;
    assert!(!candidate(snap));
}

#[test]
fn read_only_parent_blocks_child() {
    let mut snap = mounted_partition();
    snap.sysfs_blocks[0].ro = "1".into();
    assert!(!candidate(snap));
}

#[test]
fn ambiguous_device_number_blocks_child() {
    let mut snap = mounted_partition();
    snap.sysfs_blocks
        .push(usb_disk("sdc", "8:16", Some("other")));
    assert!(!candidate(snap));
}

#[test]
fn requires_a_writable_mount_and_superblock() {
    for mount in [
        "",
        "50 25 8:17 / /mnt/demo ro - exfat /dev/sdb1 rw",
        "50 25 8:17 / /mnt/demo rw - exfat /dev/sdb1 ro",
    ] {
        let mut snap = mounted_partition();
        snap.mountinfo_text = mount.into();
        assert!(!candidate(snap), "{mount}");
    }
}

#[test]
fn whitespace_is_not_an_identity() {
    let mut snap = mounted_partition();
    snap.sysfs_blocks[0].serial = Some("   ".into());
    assert!(!candidate(snap));
}

#[test]
fn unresolved_swap_file_blocks_eligibility() {
    let mut snap = mounted_partition();
    snap.swaps_text = "/mnt/demo/swap file 4096 0 -1".into();
    assert!(!candidate(snap));
}

#[test]
fn repeated_kernel_name_cannot_hide_read_only_media() {
    let mut snap = mounted_partition();
    snap.sysfs_blocks[0].ro = "1".into();
    snap.sysfs_blocks
        .push(usb_disk("sdb", "8:48", Some("other")));
    assert!(!candidate(snap));
}

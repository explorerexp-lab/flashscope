//! Deterministic offline tests for `flashscope-platform-macos` (`FS-008`).
//! Uses synthetic in-memory metadata exclusively; no live Disk Arbitration, IOKit, or diskutil.

use flashscope_platform_macos::discover_macos_topology;
use flashscope_platform_macos::events::{MacOsDeviceEvent, MacOsSessionTracker};
use flashscope_platform_macos::parser::{
    BsdIdentifier, ParseError, SmartAvailability, parse_bsd_name, validate_snapshot,
};
use flashscope_platform_macos::raw::{
    InMemoryMacOsSource, MacOsMetadataSource, RawApfsContainer, RawApfsPhysicalStore,
    RawApfsVolume, RawMacOsDisk, RawMacOsSnapshot, SourceError,
};
use flashscope_platform_macos::safety::MacOsSafetyFlag;
use flashscope_platform_macos::topology::MacOsAnomaly;

fn ext_usb_whole(bsd: &str, reg_id: u64, serial: Option<&str>) -> RawMacOsDisk {
    RawMacOsDisk {
        bsd_name: bsd.to_string(),
        io_registry_entry_id: reg_id,
        media_whole: true,
        is_internal: false,
        protocol: "USB".to_string(),
        removable: true,
        ejectable: true,
        writable: true,
        size_bytes: 64_000_000_000,
        serial_number: serial.map(str::to_string),
        smart_status: "unsupported".to_string(),
        apple_silicon_host: true,
        ..Default::default()
    }
}

fn ext_usb_slice(bsd: &str, parent: &str, reg_id: u64, mount: Option<&str>) -> RawMacOsDisk {
    RawMacOsDisk {
        bsd_name: bsd.to_string(),
        io_registry_entry_id: reg_id,
        parent_bsd_name: Some(parent.to_string()),
        media_whole: false,
        is_internal: false,
        protocol: "USB".to_string(),
        removable: true,
        ejectable: true,
        writable: true,
        size_bytes: 63_900_000_000,
        volume_kind: Some("exfat".to_string()),
        mount_point: mount.map(str::to_string),
        ..Default::default()
    }
}

fn base_external_snapshot() -> RawMacOsSnapshot {
    RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk4", 4000, Some("SYNTH-MAC-USB-01")),
            ext_usb_slice("disk4s1", "disk4", 4001, Some("/Volumes/SYNTH_USB")),
        ],
        ..Default::default()
    }
}

#[test]
fn t01_eligible_usb_flash_drive_positive_control() {
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(
        &InMemoryMacOsSource::new(base_external_snapshot()),
        &mut tracker,
    )
    .unwrap();
    let obs = &out.safety["disk4s1"];
    assert!(obs.s2_eligible);
    assert!(obs.flags.is_empty());
    assert_eq!(
        obs.smart_availability,
        SmartAvailability::UnavailableUsbBridge
    );
}

#[test]
fn t02_eligible_sd_card_reader_positive_control() {
    let mut snap = base_external_snapshot();
    snap.disks[0].protocol = "SD".to_string();
    snap.disks[1].protocol = "SD".to_string();
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety["disk4s1"].s2_eligible);
}

#[test]
fn t03_eligible_single_volume_thunderbolt_ssd_positive_control() {
    let mut snap = base_external_snapshot();
    snap.disks[0].protocol = "Thunderbolt".to_string();
    snap.disks[0].smart_status = "supported".to_string();
    snap.disks[1].protocol = "Thunderbolt".to_string();
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety["disk4s1"].s2_eligible);
    assert_eq!(
        out.safety["disk4s1"].smart_availability,
        SmartAvailability::Supported
    );
}

#[test]
fn t04_internal_apple_fabric_system_and_data_volumes_protected() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            RawMacOsDisk {
                bsd_name: "disk0".to_string(),
                io_registry_entry_id: 100,
                media_whole: true,
                is_internal: true,
                protocol: "AppleFabric".to_string(),
                writable: true,
                size_bytes: 512_000_000_000,
                serial_number: Some("SYNTH-APPL-00".to_string()),
                smart_status: "supported".to_string(),
                apple_silicon_host: true,
                ..Default::default()
            },
            RawMacOsDisk {
                bsd_name: "disk0s1".to_string(),
                io_registry_entry_id: 101,
                parent_bsd_name: Some("disk0".to_string()),
                is_internal: true,
                is_efi_partition: true,
                writable: true,
                size_bytes: 300_000_000,
                ..Default::default()
            },
            RawMacOsDisk {
                bsd_name: "disk0s2".to_string(),
                io_registry_entry_id: 102,
                parent_bsd_name: Some("disk0".to_string()),
                is_internal: true,
                writable: true,
                size_bytes: 500_000_000_000,
                ..Default::default()
            },
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk0s2".to_string(),
            container_bsd_name: "disk3".to_string(),
            backing_partition_bsd_name: "disk0s2".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk3".to_string(),
            container_uuid: "AAAA-1111".to_string(),
            physical_store_bsds: vec!["disk0s2".to_string()],
            has_local_snapshots: true,
        }],
        apfs_volumes: vec![
            RawApfsVolume {
                volume_bsd_name: "disk3s1".to_string(),
                container_bsd_name: "disk3".to_string(),
                volume_uuid: "V-SYS".to_string(),
                roles: vec!["System".to_string()],
                mount_point: Some("/".to_string()),
                writable: false,
                size_bytes: 15_000_000_000,
                ..Default::default()
            },
            RawApfsVolume {
                volume_bsd_name: "disk3s5".to_string(),
                container_bsd_name: "disk3".to_string(),
                volume_uuid: "V-DATA".to_string(),
                roles: vec!["Data".to_string()],
                encrypted: true,
                filevault: true,
                mount_point: Some("/System/Volumes/Data".to_string()),
                writable: true,
                size_bytes: 400_000_000_000,
            },
        ],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk3s1"]
            .flags
            .contains(&MacOsSafetyFlag::ActiveSystemVolume)
    );
    assert!(
        out.safety["disk3s5"]
            .flags
            .contains(&MacOsSafetyFlag::DataVolume)
    );
    assert!(
        out.safety["disk3s5"]
            .flags
            .contains(&MacOsSafetyFlag::FileVaultOrEncryptedStorage)
    );
    assert!(
        out.safety["disk0s1"]
            .flags
            .contains(&MacOsSafetyFlag::EfiPartition)
    );
}

#[test]
fn t05_preboot_recovery_and_vm_roles_protected() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk5", 500, Some("SYNTH-ROLES")),
            ext_usb_slice("disk5s1", "disk5", 501, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk5s1".to_string(),
            container_bsd_name: "disk6".to_string(),
            backing_partition_bsd_name: "disk5s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk6".to_string(),
            container_uuid: "BBBB-2222".to_string(),
            physical_store_bsds: vec!["disk5s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![
            RawApfsVolume {
                volume_bsd_name: "disk6s1".to_string(),
                container_bsd_name: "disk6".to_string(),
                volume_uuid: "V-PRE".to_string(),
                roles: vec!["Preboot".to_string()],
                mount_point: Some("/System/Volumes/Preboot".to_string()),
                writable: true,
                size_bytes: 1_000_000_000,
                ..Default::default()
            },
            RawApfsVolume {
                volume_bsd_name: "disk6s2".to_string(),
                container_bsd_name: "disk6".to_string(),
                volume_uuid: "V-REC".to_string(),
                roles: vec!["Recovery".to_string()],
                writable: true,
                size_bytes: 1_000_000_000,
                ..Default::default()
            },
            RawApfsVolume {
                volume_bsd_name: "disk6s3".to_string(),
                container_bsd_name: "disk6".to_string(),
                volume_uuid: "V-VM".to_string(),
                roles: vec!["VM".to_string()],
                mount_point: Some("/private/var/vm".to_string()),
                writable: true,
                size_bytes: 2_000_000_000,
                ..Default::default()
            },
        ],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    for v in ["disk6s1", "disk6s2", "disk6s3"] {
        assert!(
            out.safety[v]
                .flags
                .contains(&MacOsSafetyFlag::PrebootOrRecoveryOrVmVolume)
        );
    }
}

#[test]
fn t06_external_boot_usb4_disk_never_inferred_s2_eligible() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            RawMacOsDisk {
                bsd_name: "disk7".to_string(),
                io_registry_entry_id: 700,
                media_whole: true,
                is_internal: false,
                protocol: "USB4".to_string(),
                writable: true,
                size_bytes: 1_000_000_000_000,
                serial_number: Some("SYNTH-EXTBOOT".to_string()),
                smart_status: "supported".to_string(),
                ..Default::default()
            },
            ext_usb_slice("disk7s1", "disk7", 701, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk7s1".to_string(),
            container_bsd_name: "disk8".to_string(),
            backing_partition_bsd_name: "disk7s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk8".to_string(),
            container_uuid: "CCCC-3333".to_string(),
            physical_store_bsds: vec!["disk7s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![
            RawApfsVolume {
                volume_bsd_name: "disk8s1".to_string(),
                container_bsd_name: "disk8".to_string(),
                volume_uuid: "V-EXT-SYS".to_string(),
                roles: vec!["System".to_string()],
                mount_point: Some("/".to_string()),
                writable: false,
                size_bytes: 20_000_000_000,
                ..Default::default()
            },
            RawApfsVolume {
                volume_bsd_name: "disk8s2".to_string(),
                container_bsd_name: "disk8".to_string(),
                volume_uuid: "V-EXT-SCRATCH".to_string(),
                roles: vec!["None".to_string()],
                mount_point: Some("/Volumes/Scratch".to_string()),
                writable: true,
                size_bytes: 100_000_000_000,
                ..Default::default()
            },
        ],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk8s2"]
            .flags
            .contains(&MacOsSafetyFlag::ExternalBootDisk)
    );
    assert!(
        out.safety["disk8s2"]
            .flags
            .contains(&MacOsSafetyFlag::SharedApfsContainer)
    );
    assert!(!out.safety["disk8s2"].s2_eligible);
}

#[test]
fn t07_shared_apfs_container_blocks_empty_sibling_volume() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk4", 400, Some("SYNTH-APFS-SHR")),
            ext_usb_slice("disk4s1", "disk4", 401, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk4s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            backing_partition_bsd_name: "disk4s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "DDDD-4444".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![
            RawApfsVolume {
                volume_bsd_name: "disk5s1".to_string(),
                container_bsd_name: "disk5".to_string(),
                volume_uuid: "V-1".to_string(),
                mount_point: Some("/Volumes/Test".to_string()),
                writable: true,
                size_bytes: 30_000_000_000,
                ..Default::default()
            },
            RawApfsVolume {
                volume_bsd_name: "disk5s2".to_string(),
                container_bsd_name: "disk5".to_string(),
                volume_uuid: "V-2".to_string(),
                mount_point: Some("/Volumes/Backup".to_string()),
                writable: true,
                size_bytes: 30_000_000_000,
                ..Default::default()
            },
        ],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk5s1"]
            .flags
            .contains(&MacOsSafetyFlag::SharedApfsContainer)
    );
    assert!(!out.safety["disk5s1"].s2_eligible);
}

#[test]
fn t08_apfs_local_snapshots_trigger_shared_container_flag() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk4", 400, Some("SYNTH-SNAP")),
            ext_usb_slice("disk4s1", "disk4", 401, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk4s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            backing_partition_bsd_name: "disk4s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "EEEE-5555".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string()],
            has_local_snapshots: true,
        }],
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk5s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            volume_uuid: "V-ONLY".to_string(),
            mount_point: Some("/Volumes/Snap".to_string()),
            writable: true,
            size_bytes: 60_000_000_000,
            ..Default::default()
        }],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk5s1"]
            .flags
            .contains(&MacOsSafetyFlag::SharedApfsContainer)
    );
}

#[test]
fn t09_fusion_or_multi_store_apfs_container_flagged() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk4", 400, Some("SYNTH-FUS-1")),
            ext_usb_slice("disk4s1", "disk4", 401, None),
            ext_usb_whole("disk5", 500, Some("SYNTH-FUS-2")),
            ext_usb_slice("disk5s1", "disk5", 501, None),
        ],
        apfs_stores: vec![
            RawApfsPhysicalStore {
                store_bsd_name: "disk4s1".to_string(),
                container_bsd_name: "disk6".to_string(),
                backing_partition_bsd_name: "disk4s1".to_string(),
            },
            RawApfsPhysicalStore {
                store_bsd_name: "disk5s1".to_string(),
                container_bsd_name: "disk6".to_string(),
                backing_partition_bsd_name: "disk5s1".to_string(),
            },
        ],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk6".to_string(),
            container_uuid: "FFFF-6666".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string(), "disk5s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk6s1".to_string(),
            container_bsd_name: "disk6".to_string(),
            volume_uuid: "V-FUS".to_string(),
            mount_point: Some("/Volumes/Fusion".to_string()),
            writable: true,
            size_bytes: 120_000_000_000,
            ..Default::default()
        }],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk6s1"]
            .flags
            .contains(&MacOsSafetyFlag::FusionOrMultiStoreContainer)
    );
    assert!(!out.safety["disk6s1"].s2_eligible);
}

#[test]
fn t10_disk_image_backing_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks[0].is_disk_image = true;
    snap.disks[0].protocol = "DiskImage".to_string();
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::DiskImageBacking)
    );
}

#[test]
fn t11_read_only_parent_and_volume_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks[0].writable = false;
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::ReadOnlyMediaOrVolume)
    );
}

#[test]
fn t12_unmounted_volume_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks[1].mount_point = None;
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::NoMountedVolume)
    );
}

#[test]
fn t13_duplicate_serials_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks
        .push(ext_usb_whole("disk9", 9000, Some("SYNTH-MAC-USB-01")));
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.duplicate_serials.contains("SYNTH-MAC-USB-01"));
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::AmbiguousIdentity)
    );
}

#[test]
fn t14_missing_serial_and_media_uuid_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks[0].serial_number = None;
    snap.disks[0].media_uuid = None;
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::AmbiguousIdentity)
    );
}

#[test]
fn t15_duplicate_bsd_and_registry_id_anomalies() {
    let mut snap = base_external_snapshot();
    snap.disks
        .push(ext_usb_whole("disk9", 4000, Some("SYNTH-OTHER")));
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .contains(&MacOsAnomaly::DuplicateRegistryId(4000))
    );
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t16_cyclic_parent_bsd_terminates_safely() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            RawMacOsDisk {
                bsd_name: "disk4".to_string(),
                parent_bsd_name: Some("disk4s1".to_string()),
                writable: true,
                size_bytes: 1000,
                ..Default::default()
            },
            RawMacOsDisk {
                bsd_name: "disk4s1".to_string(),
                parent_bsd_name: Some("disk4".to_string()),
                writable: true,
                size_bytes: 1000,
                mount_point: Some("/Volumes/Cycle".to_string()),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::CyclicTopology)
    );
}

#[test]
fn t17_unresolved_apfs_container_flagged() {
    let snap = RawMacOsSnapshot {
        disks: Vec::new(),
        apfs_stores: Vec::new(),
        apfs_containers: Vec::new(),
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk9s1".to_string(),
            container_bsd_name: "disk9".to_string(),
            volume_uuid: "V-ORPHAN".to_string(),
            mount_point: Some("/Volumes/Orphan".to_string()),
            writable: true,
            size_bytes: 10_000,
            ..Default::default()
        }],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk9s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t18_conflicting_mount_point_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks
        .push(ext_usb_whole("disk9", 9000, Some("SYNTH-B")));
    snap.disks.push(ext_usb_slice(
        "disk9s1",
        "disk9",
        9001,
        Some("/Volumes/SYNTH_USB"),
    ));
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, MacOsAnomaly::ConflictingMountPoint { .. }))
    );
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t19_bsd_name_parser_validation() {
    assert_eq!(
        parse_bsd_name("disk12s1s2"),
        Ok(BsdIdentifier {
            disk: 12,
            slice: Some(1),
            subslice: Some(2),
        })
    );
    for bad in ["/dev/disk0", "disk", "disk0s", "sda1", "disk0s1s2s3", ""] {
        assert!(matches!(
            parse_bsd_name(bad),
            Err(ParseError::InvalidBsdName(_))
        ));
    }
}

#[test]
fn t20_empty_container_uuid_rejected() {
    let snap = RawMacOsSnapshot {
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "   ".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string()],
            has_local_snapshots: false,
        }],
        ..Default::default()
    };
    assert_eq!(
        validate_snapshot(&snap),
        Err(ParseError::EmptyField("container_uuid"))
    );
}

#[test]
fn t21_zero_size_disk_flagged_incomplete() {
    let mut snap = base_external_snapshot();
    snap.disks[1].size_bytes = 0;
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t22_hotplug_media_swap_and_bsd_reuse() {
    let mut tracker = MacOsSessionTracker::new();
    tracker.apply_event(&MacOsDeviceEvent::DiskAppeared {
        bsd_name: "disk4".to_string(),
        io_registry_entry_id: 4000,
        serial: Some("CARD-A".to_string()),
    });
    let sess_a = tracker.sessions()["disk4"].session_id.clone();

    tracker.apply_event(&MacOsDeviceEvent::MediaReplaced {
        bsd_name: "disk4".to_string(),
        new_registry_entry_id: 4099,
        new_serial: Some("CARD-B".to_string()),
    });
    assert_ne!(tracker.sessions()["disk4"].session_id, sess_a);
    assert!(tracker.rescan_required());

    tracker.apply_event(&MacOsDeviceEvent::BsdNameReused {
        bsd_name: "disk4".to_string(),
        new_registry_entry_id: 5001,
    });
    assert_eq!(tracker.sessions()["disk4"].io_registry_entry_id, 5001);
}

#[test]
fn t23_events_lost_blocks_s2_and_source_error_propagates() {
    let mut tracker = MacOsSessionTracker::new();
    tracker.apply_event(&MacOsDeviceEvent::DiskAppeared {
        bsd_name: "disk4".to_string(),
        io_registry_entry_id: 4000,
        serial: Some("SYNTH-MAC-USB-01".to_string()),
    });
    let mut snap = base_external_snapshot();
    snap.events_lost = true;
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(out.rescan_required);
    assert!(!out.sessions["disk4"].valid);
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::RescanRequired)
    );
    assert!(!out.safety["disk4s1"].s2_eligible);

    struct FailingSource;
    impl MacOsMetadataSource for FailingSource {
        fn collect_snapshot(&self) -> Result<RawMacOsSnapshot, SourceError> {
            Err(SourceError {
                message: "simulated DiskArbitration failure".to_string(),
            })
        }
    }
    assert!(discover_macos_topology(&FailingSource, &mut tracker).is_err());
}

#[test]
fn t24_external_usb_smart_unavailable_without_kext() {
    let mut snap = base_external_snapshot();
    snap.disks[0].apple_silicon_host = true;
    snap.disks[0].smart_status = "not supported".to_string();
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert_eq!(
        out.safety["disk4s1"].smart_availability,
        SmartAvailability::UnavailableUsbBridge
    );
    // Missing USB SMART alone does not mark an eligible USB stick unsafe; it records unavailability.
    assert!(out.safety["disk4s1"].s2_eligible);
}

#[test]
fn t25_protected_sibling_partition_on_external_drive() {
    let mut snap = base_external_snapshot();
    snap.disks.push(ext_usb_slice(
        "disk4s2",
        "disk4",
        4002,
        Some("/Volumes/Extra"),
    ));
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::ProtectedSiblingPartition)
    );
    assert!(!out.safety["disk4s1"].s2_eligible);
}

#[test]
fn t26_nvme_pci_internal_without_apfs_still_protected() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            RawMacOsDisk {
                bsd_name: "disk0".to_string(),
                io_registry_entry_id: 100,
                media_whole: true,
                is_internal: true,
                protocol: "PCI".to_string(),
                writable: true,
                size_bytes: 500_000_000_000,
                serial_number: Some("SYNTH-PCI".to_string()),
                smart_status: "supported".to_string(),
                ..Default::default()
            },
            RawMacOsDisk {
                bsd_name: "disk0s1".to_string(),
                io_registry_entry_id: 101,
                parent_bsd_name: Some("disk0".to_string()),
                is_internal: true,
                protocol: "PCI".to_string(),
                writable: true,
                size_bytes: 500_000_000_000,
                mount_point: Some("/Volumes/Scratch".to_string()),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk0s1"]
            .flags
            .contains(&MacOsSafetyFlag::InternalBusProtected)
    );
}

#[test]
fn t27_apfs_single_volume_external_thunderbolt_eligible() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            RawMacOsDisk {
                bsd_name: "disk4".to_string(),
                io_registry_entry_id: 400,
                media_whole: true,
                is_internal: false,
                protocol: "Thunderbolt".to_string(),
                writable: true,
                size_bytes: 1_000_000_000_000,
                serial_number: Some("SYNTH-TB-APFS".to_string()),
                smart_status: "supported".to_string(),
                ..Default::default()
            },
            ext_usb_slice("disk4s1", "disk4", 401, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk4s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            backing_partition_bsd_name: "disk4s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "TB-SINGLE".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk5s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            volume_uuid: "V-TB-ONLY".to_string(),
            mount_point: Some("/Volumes/TB_Test".to_string()),
            writable: true,
            size_bytes: 999_000_000_000,
            ..Default::default()
        }],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety["disk5s1"].s2_eligible);
    assert_eq!(
        out.safety["disk5s1"].smart_availability,
        SmartAvailability::Supported
    );
}

#[test]
fn t28_duplicate_apfs_volume_uuid_marks_unknown() {
    let mut snap = base_external_snapshot();
    snap.apfs_stores.push(RawApfsPhysicalStore {
        store_bsd_name: "disk4s1".to_string(),
        container_bsd_name: "disk5".to_string(),
        backing_partition_bsd_name: "disk4s1".to_string(),
    });
    snap.apfs_containers.push(RawApfsContainer {
        container_bsd_name: "disk5".to_string(),
        container_uuid: "DUP-UUID".to_string(),
        physical_store_bsds: vec!["disk4s1".to_string()],
        has_local_snapshots: false,
    });
    snap.apfs_volumes.push(RawApfsVolume {
        volume_bsd_name: "disk5s1".to_string(),
        container_bsd_name: "disk5".to_string(),
        volume_uuid: "SAME-UUID".to_string(),
        mount_point: Some("/Volumes/A".to_string()),
        writable: true,
        size_bytes: 1000,
        ..Default::default()
    });
    snap.apfs_volumes.push(RawApfsVolume {
        volume_bsd_name: "disk5s2".to_string(),
        container_bsd_name: "disk5".to_string(),
        volume_uuid: "same-uuid".to_string(),
        mount_point: Some("/Volumes/B".to_string()),
        writable: true,
        size_bytes: 1000,
        ..Default::default()
    });
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, MacOsAnomaly::DuplicateVolumeUuid(_)))
    );
}

#[test]
fn t29_unresolved_apfs_store_flagged() {
    let snap = RawMacOsSnapshot {
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "MISSING-STORE".to_string(),
            physical_store_bsds: vec!["disk4s9".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk5s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            volume_uuid: "V-1".to_string(),
            mount_point: Some("/Volumes/X".to_string()),
            writable: true,
            size_bytes: 1000,
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk5s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t30_disk_disappeared_invalidates_matching_session() {
    let mut tracker = MacOsSessionTracker::new();
    tracker.apply_event(&MacOsDeviceEvent::DiskAppeared {
        bsd_name: "disk4".to_string(),
        io_registry_entry_id: 4000,
        serial: Some("SYNTH".to_string()),
    });
    tracker.apply_event(&MacOsDeviceEvent::DiskDisappeared {
        bsd_name: "disk4".to_string(),
        io_registry_entry_id: 4000,
    });
    assert!(!tracker.sessions()["disk4"].valid);
    assert!(tracker.rescan_required());
}

#[test]
fn t31_apfs_encrypted_without_filevault_flagged() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk4", 400, Some("SYNTH-ENC")),
            ext_usb_slice("disk4s1", "disk4", 401, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk4s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            backing_partition_bsd_name: "disk4s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "ENC-ONLY".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk5s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            volume_uuid: "V-ENC".to_string(),
            encrypted: true,
            filevault: false,
            mount_point: Some("/Volumes/Enc".to_string()),
            writable: true,
            size_bytes: 50_000_000_000,
            ..Default::default()
        }],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk5s1"]
            .flags
            .contains(&MacOsSafetyFlag::FileVaultOrEncryptedStorage)
    );
}

#[test]
fn t32_duplicate_bsd_name_on_whole_disk_flagged() {
    let mut snap = base_external_snapshot();
    snap.disks
        .push(ext_usb_whole("disk4", 9999, Some("SYNTH-DUP-BSD")));
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .contains(&MacOsAnomaly::DuplicateBsdName("disk4".to_string()))
    );
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t33_unresolved_parent_bsd_flagged() {
    let snap = RawMacOsSnapshot {
        disks: vec![ext_usb_slice(
            "disk4s1",
            "disk99",
            401,
            Some("/Volumes/OrphanSlice"),
        )],
        ..Default::default()
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t34_read_only_apfs_volume_flagged() {
    let snap = RawMacOsSnapshot {
        disks: vec![
            ext_usb_whole("disk4", 400, Some("SYNTH-RO")),
            ext_usb_slice("disk4s1", "disk4", 401, None),
        ],
        apfs_stores: vec![RawApfsPhysicalStore {
            store_bsd_name: "disk4s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            backing_partition_bsd_name: "disk4s1".to_string(),
        }],
        apfs_containers: vec![RawApfsContainer {
            container_bsd_name: "disk5".to_string(),
            container_uuid: "RO-VOL".to_string(),
            physical_store_bsds: vec!["disk4s1".to_string()],
            has_local_snapshots: false,
        }],
        apfs_volumes: vec![RawApfsVolume {
            volume_bsd_name: "disk5s1".to_string(),
            container_bsd_name: "disk5".to_string(),
            volume_uuid: "V-RO".to_string(),
            mount_point: Some("/Volumes/RO".to_string()),
            writable: false,
            size_bytes: 50_000_000_000,
            ..Default::default()
        }],
        events_lost: false,
    };
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk5s1"]
            .flags
            .contains(&MacOsSafetyFlag::ReadOnlyMediaOrVolume)
    );
}

#[test]
fn t35_external_sata_enclosure_with_supported_smart() {
    let mut snap = base_external_snapshot();
    snap.disks[0].protocol = "SATA".to_string();
    snap.disks[0].smart_status = "supported".to_string();
    snap.disks[1].protocol = "SATA".to_string();
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety["disk4s1"].s2_eligible);
    assert_eq!(
        out.safety["disk4s1"].smart_availability,
        SmartAvailability::Supported
    );
}

#[test]
fn t36_whitespace_serial_treated_as_missing_identity() {
    let mut snap = base_external_snapshot();
    snap.disks[0].serial_number = Some("   ".to_string());
    snap.disks[0].media_uuid = Some("   ".to_string());
    let mut tracker = MacOsSessionTracker::new();
    let out = discover_macos_topology(&InMemoryMacOsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety["disk4s1"]
            .flags
            .contains(&MacOsSafetyFlag::AmbiguousIdentity)
    );
}

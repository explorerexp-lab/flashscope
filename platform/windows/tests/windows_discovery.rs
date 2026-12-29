//! Deterministic offline tests for `flashscope-platform-windows` (`FS-009`).
//! Uses synthetic in-memory metadata exclusively; no live Win32 or hardware access.

use flashscope_platform_windows::discover_windows_topology;
use flashscope_platform_windows::events::{WindowsDeviceEvent, WindowsSessionTracker};
use flashscope_platform_windows::parser::{
    ParseError, checked_extent_end, parse_drive_letter, parse_physical_drive_number,
    parse_volume_guid, validate_snapshot,
};
use flashscope_platform_windows::raw::{
    InMemoryWindowsSource, RawDiskExtent, RawPartition, RawPhysicalDisk, RawStoragePool, RawVolume,
    RawWindowsSnapshot, SourceError, WindowsMetadataSource,
};
use flashscope_platform_windows::safety::WindowsSafetyFlag;
use flashscope_platform_windows::topology::WindowsAnomaly;

const GUID_SYS: &str = r"\\?\Volume{11111111-1111-1111-1111-111111111111}\";
const GUID_EXT: &str = r"\\?\Volume{22222222-2222-2222-2222-222222222222}\";
const GUID_ALT: &str = r"\\?\Volume{33333333-3333-3333-3333-333333333333}\";

fn sys_disk() -> RawPhysicalDisk {
    RawPhysicalDisk {
        disk_number: 0,
        device_path: r"\\.\PhysicalDrive0".to_string(),
        pnp_instance_id: r"SCSI\DISK&VEN_SYNTH&PROD_NVME\0000".to_string(),
        bus_type: "Nvme".to_string(),
        serial_number: Some("SYNTH-SYS-00".to_string()),
        size_bytes: 512_000_000_000,
        is_removable: false,
        ..Default::default()
    }
}

fn sys_volume(mount: &str) -> RawVolume {
    RawVolume {
        volume_guid: GUID_SYS.to_string(),
        mount_paths: vec![mount.to_string()],
        filesystem: "ntfs".to_string(),
        size_bytes: 500_000_000_000,
        extents: vec![RawDiskExtent {
            disk_number: 0,
            starting_offset: 1048576,
            extent_length: 500_000_000_000,
        }],
        ..Default::default()
    }
}

fn ext_usb_disk(num: u32, serial: Option<&str>) -> RawPhysicalDisk {
    RawPhysicalDisk {
        disk_number: num,
        device_path: format!(r"\\.\PhysicalDrive{num}"),
        pnp_instance_id: format!(r"USBSTOR\DISK&VEN_SYNTH&PROD_USB\{num}"),
        bus_type: "Usb".to_string(),
        serial_number: serial.map(str::to_string),
        size_bytes: 64_000_000_000,
        is_removable: true,
        ..Default::default()
    }
}

fn ext_volume(guid: &str, disk_num: u32, mount: &str) -> RawVolume {
    RawVolume {
        volume_guid: guid.to_string(),
        mount_paths: vec![mount.to_string()],
        filesystem: "exfat".to_string(),
        size_bytes: 63_900_000_000,
        extents: vec![RawDiskExtent {
            disk_number: disk_num,
            starting_offset: 1048576,
            extent_length: 63_900_000_000,
        }],
        ..Default::default()
    }
}

fn base_snapshot() -> RawWindowsSnapshot {
    RawWindowsSnapshot {
        disks: vec![sys_disk(), ext_usb_disk(1, Some("SYNTH-USB-01"))],
        partitions: vec![
            RawPartition {
                disk_number: 0,
                partition_number: 1,
                starting_offset: 1048576,
                partition_length: 500_000_000_000,
                role: "system".to_string(),
            },
            RawPartition {
                disk_number: 1,
                partition_number: 1,
                starting_offset: 1048576,
                partition_length: 63_900_000_000,
                role: "data".to_string(),
            },
        ],
        volumes: vec![sys_volume(r"C:\"), ext_volume(GUID_EXT, 1, r"E:\")],
        storage_pools: Vec::new(),
        windows_system_root: r"C:\Windows".to_string(),
        pagefile_paths: vec![r"C:\pagefile.sys".to_string()],
        events_lost: false,
    }
}

#[test]
fn t01_eligible_usb_flash_drive_positive_control() {
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(base_snapshot()), &mut tracker)
        .unwrap();
    let obs = &out.safety[GUID_EXT];
    assert!(obs.s2_eligible);
    assert!(obs.flags.is_empty());
}

#[test]
fn t02_eligible_external_usb_ssd_positive_control() {
    let mut snap = base_snapshot();
    snap.disks[1].is_removable = false; // Fixed external USB SSD still has BusType::Usb
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety[GUID_EXT].s2_eligible);
}

#[test]
fn t03_eligible_sd_card_reader_positive_control() {
    let mut snap = base_snapshot();
    snap.disks[1].bus_type = "Sd".to_string();
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(out.safety[GUID_EXT].s2_eligible);
}

#[test]
fn t04_internal_nvme_and_sata_protected() {
    let mut snap = base_snapshot();
    snap.disks[1].bus_type = "Sata".to_string();
    snap.disks[1].is_removable = false;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_SYS]
            .flags
            .contains(&WindowsSafetyFlag::InternalBusProtected)
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::InternalBusProtected)
    );
    assert!(!out.safety[GUID_EXT].s2_eligible);
}

#[test]
fn t05_windows_installed_on_non_c_drive_dynamically_detected() {
    let mut snap = base_snapshot();
    snap.volumes[0].mount_paths = vec![r"D:\".to_string()];
    snap.windows_system_root = r"D:\Windows".to_string();
    snap.pagefile_paths = vec![r"D:\pagefile.sys".to_string()];
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_SYS]
            .flags
            .contains(&WindowsSafetyFlag::WindowsSystemVolume)
    );
    assert!(!out.safety[GUID_SYS].s2_eligible);
}

#[test]
fn t06_windows_installed_on_folder_mount_detected() {
    let mut snap = base_snapshot();
    snap.volumes[0].mount_paths = vec![r"X:\OSRoot\".to_string()];
    snap.windows_system_root = r"X:\OSRoot\Windows".to_string();
    snap.pagefile_paths = vec![r"X:\OSRoot\pagefile.sys".to_string()];
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_SYS]
            .flags
            .contains(&WindowsSafetyFlag::WindowsSystemVolume)
    );
}

#[test]
fn t07_unresolved_windows_system_root_marks_unknown() {
    let mut snap = base_snapshot();
    snap.windows_system_root = r"Z:\Windows".to_string();
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, WindowsAnomaly::UnresolvedSystemRoot(_)))
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t08_efi_partition_on_disk_blocks_s2() {
    let mut snap = base_snapshot();
    snap.partitions.push(RawPartition {
        disk_number: 1,
        partition_number: 2,
        starting_offset: 64_000_000_000,
        partition_length: 100_000_000,
        role: "efi".to_string(),
    });
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::BootOrEfiPartition)
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ProtectedSiblingPartition)
    );
}

#[test]
fn t09_recovery_and_msr_partitions_block_s2() {
    let mut snap = base_snapshot();
    snap.partitions.push(RawPartition {
        disk_number: 1,
        partition_number: 2,
        starting_offset: 64_000_000_000,
        partition_length: 500_000_000,
        role: "recovery".to_string(),
    });
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::RecoveryOrMsrPartition)
    );
}

#[test]
fn t10_active_pagefile_on_external_volume_detected() {
    let mut snap = base_snapshot();
    snap.pagefile_paths.push(r"E:\pagefile.sys".to_string());
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ActivePagefileVolume)
    );
    assert!(!out.safety[GUID_EXT].s2_eligible);
}

#[test]
fn t11_unresolved_pagefile_marks_topology_ambiguous() {
    let mut snap = base_snapshot();
    snap.pagefile_paths.push(r"Q:\pagefile.sys".to_string());
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, WindowsAnomaly::UnresolvedPagefile(_)))
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t12_protected_sibling_volume_on_same_disk() {
    let mut snap = base_snapshot();
    snap.volumes.push(ext_volume(GUID_ALT, 1, r"F:\"));
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ProtectedSiblingPartition)
    );
}

#[test]
fn t13_multiple_extents_on_single_disk_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].extents.push(RawDiskExtent {
        disk_number: 1,
        starting_offset: 64_000_000_000,
        extent_length: 1_000_000,
    });
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::MultipleExtentsOnDisk)
    );
    assert!(!out.safety[GUID_EXT].s2_eligible);
}

#[test]
fn t14_volume_spanning_multiple_disks_flagged() {
    let mut snap = base_snapshot();
    snap.disks.push(ext_usb_disk(2, Some("SYNTH-USB-02")));
    snap.volumes[1].extents.push(RawDiskExtent {
        disk_number: 2,
        starting_offset: 1048576,
        extent_length: 10_000_000,
    });
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::MultiDiskSpanningVolume)
    );
}

#[test]
fn t15_storage_spaces_virtual_disk_expands_pool() {
    let mut snap = base_snapshot();
    snap.disks.push(ext_usb_disk(2, Some("SYNTH-POOL-2")));
    snap.disks[1].bus_type = "Spaces".to_string();
    snap.disks[1].is_storage_space_virtual = true;
    snap.disks[1].storage_pool_id = Some("pool-1".to_string());
    snap.storage_pools.push(RawStoragePool {
        pool_id: "pool-1".to_string(),
        backing_disk_numbers: vec![1, 2],
    });
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::StorageSpacesPool)
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::MultiDiskSpanningVolume)
    );
}

#[test]
fn t16_unresolved_storage_spaces_pool_flagged() {
    let mut snap = base_snapshot();
    snap.disks[1].bus_type = "Spaces".to_string();
    snap.disks[1].is_storage_space_virtual = true;
    snap.disks[1].storage_pool_id = Some("missing-pool".to_string());
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t17_virtual_disk_flagged() {
    let mut snap = base_snapshot();
    snap.disks[1].bus_type = "FileBackedVirtual".to_string();
    snap.disks[1].is_virtual_disk = true;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::VirtualDisk)
    );
}

#[test]
fn t18_bitlocker_protected_volume_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].bitlocker_protected = true;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::BitLockerProtected)
    );
}

#[test]
fn t19_reparse_point_folder_mount_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].mount_paths = vec![r"C:\Mounts\Target\".to_string()];
    snap.volumes[1].has_reparse_point = true;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ReparsePointOrMountAlias)
    );
}

#[test]
fn t20_multiple_mount_paths_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1]
        .mount_paths
        .push(r"C:\Mounts\Extra\".to_string());
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::MultipleMountPaths)
    );
}

#[test]
fn t21_read_only_parent_disk_flagged() {
    let mut snap = base_snapshot();
    snap.disks[1].is_read_only = true;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ReadOnlyMediaOrVolume)
    );
}

#[test]
fn t22_read_only_volume_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].is_read_only = true;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ReadOnlyMediaOrVolume)
    );
}

#[test]
fn t23_missing_mount_path_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].mount_paths.clear();
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::NoMountedVolume)
    );
}

#[test]
fn t24_zero_size_disk_or_volume_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].size_bytes = 0;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t25_missing_serial_and_unique_id_flagged() {
    let mut snap = base_snapshot();
    snap.disks[1].serial_number = Some("   ".to_string());
    snap.disks[1].unique_id = None;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::AmbiguousIdentity)
    );
}

#[test]
fn t26_duplicate_serial_numbers_flagged() {
    let mut snap = base_snapshot();
    snap.disks.push(ext_usb_disk(2, Some("SYNTH-USB-01")));
    snap.volumes.push(ext_volume(GUID_ALT, 2, r"F:\"));
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.duplicate_serials.contains("SYNTH-USB-01"));
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::AmbiguousIdentity)
    );
}

#[test]
fn t27_duplicate_disk_number_marks_ambiguous() {
    let mut snap = base_snapshot();
    snap.disks.push(ext_usb_disk(1, Some("SYNTH-USB-DUP")));
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .contains(&WindowsAnomaly::DuplicateDiskNumber(1))
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t28_duplicate_volume_guid_marks_ambiguous() {
    let mut snap = base_snapshot();
    snap.volumes.push(ext_volume(GUID_EXT, 1, r"F:\"));
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, WindowsAnomaly::DuplicateVolumeGuid(_)))
    );
}

#[test]
fn t29_duplicate_drive_letter_marks_ambiguous() {
    let mut snap = base_snapshot();
    snap.disks.push(ext_usb_disk(2, Some("SYNTH-USB-02")));
    snap.volumes.push(ext_volume(GUID_ALT, 2, r"E:\"));
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, WindowsAnomaly::DuplicateDriveLetter { letter: 'E', .. }))
    );
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::ReparsePointOrMountAlias)
    );
}

#[test]
fn t30_conflicting_mount_alias_detected() {
    let mut snap = base_snapshot();
    snap.disks.push(ext_usb_disk(2, Some("SYNTH-USB-02")));
    snap.volumes
        .push(ext_volume(GUID_ALT, 2, r"C:\Mounts\Shared"));
    snap.volumes[1].mount_paths = vec![r"C:\Mounts\Shared\".to_string()];
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, WindowsAnomaly::ConflictingMountAlias { .. }))
    );
}

#[test]
fn t31_unresolved_extent_disk_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].extents[0].disk_number = 99;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
}

#[test]
fn t32_physical_drive_path_validation() {
    assert_eq!(parse_physical_drive_number(r"\\.\PhysicalDrive0"), Ok(0));
    assert_eq!(parse_physical_drive_number(r"\\.\physicaldrive12"), Ok(12));
    assert!(matches!(
        parse_physical_drive_number(r"\\.\PhysicalDrive"),
        Err(ParseError::InvalidPhysicalDrivePath(_))
    ));
    assert!(matches!(
        parse_physical_drive_number(r"\\.\PhysicalDrive1x"),
        Err(ParseError::InvalidPhysicalDrivePath(_))
    ));

    let mut snap = base_snapshot();
    snap.disks[1].device_path = r"\\.\PhysicalDrive9".to_string();
    assert!(matches!(
        validate_snapshot(&snap),
        Err(ParseError::DiskNumberMismatch {
            expected: 1,
            path_number: 9
        })
    ));
}

#[test]
fn t33_volume_guid_and_drive_letter_validation() {
    assert_eq!(
        parse_volume_guid(r"\\?\volume{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}"),
        Ok(r"\\?\Volume{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}\".to_string())
    );
    assert!(matches!(
        parse_volume_guid(r"\\?\Volume{bad-guid}\"),
        Err(ParseError::InvalidVolumeGuid(_))
    ));
    assert_eq!(parse_drive_letter(r"d:\Windows"), Ok(Some('D')));
    assert!(matches!(
        parse_drive_letter("1:\\bad"),
        Err(ParseError::InvalidDriveLetter(_))
    ));
}

#[test]
fn t34_extent_overflow_rejected_with_checked_arithmetic() {
    assert!(matches!(
        checked_extent_end(u64::MAX - 10, 100),
        Err(ParseError::ExtentOverflow { .. })
    ));
    let mut snap = base_snapshot();
    snap.volumes[1].extents[0].starting_offset = u64::MAX - 5;
    snap.volumes[1].extents[0].extent_length = 100;
    assert!(matches!(
        validate_snapshot(&snap),
        Err(ParseError::ExtentOverflow { .. })
    ));
}

#[test]
fn t35_hotplug_media_swap_drive_letter_reuse_and_guid_change() {
    let mut tracker = WindowsSessionTracker::new();
    tracker.apply_event(&WindowsDeviceEvent::Attached {
        disk_number: 1,
        pnp_instance_id: "USB\\VID_0001\\A".to_string(),
        volume_guid: GUID_EXT.to_string(),
        drive_letter: Some('E'),
        serial: Some("CARD-A".to_string()),
    });
    let sess_a = tracker.sessions()[&1].session_id.clone();

    tracker.apply_event(&WindowsDeviceEvent::DriveLetterReused {
        letter: 'E',
        old_volume_guid: GUID_EXT.to_string(),
        new_volume_guid: GUID_ALT.to_string(),
        new_disk_number: 2,
    });
    assert!(!tracker.sessions()[&1].valid);
    assert!(tracker.sessions()[&2].valid);
    assert_ne!(tracker.sessions()[&2].session_id, sess_a);

    tracker.apply_event(&WindowsDeviceEvent::VolumeGuidChanged {
        disk_number: 2,
        old_volume_guid: GUID_ALT.to_string(),
        new_volume_guid: GUID_SYS.to_string(),
    });
    assert!(!tracker.sessions()[&2].valid);
    assert!(tracker.rescan_required());
}

#[test]
fn t36_event_loss_invalidates_sessions_and_blocks_s2() {
    let mut tracker = WindowsSessionTracker::new();
    tracker.apply_event(&WindowsDeviceEvent::Attached {
        disk_number: 1,
        pnp_instance_id: "USB\\VID_0001\\A".to_string(),
        volume_guid: GUID_EXT.to_string(),
        drive_letter: Some('E'),
        serial: Some("SYNTH-USB-01".to_string()),
    });

    let mut snap = base_snapshot();
    snap.events_lost = true;
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(out.rescan_required);
    assert!(!out.sessions[&1].valid);
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::RescanRequired)
    );
    assert!(!out.safety[GUID_EXT].s2_eligible);

    struct FailingSource;
    impl WindowsMetadataSource for FailingSource {
        fn collect_snapshot(&self) -> Result<RawWindowsSnapshot, SourceError> {
            Err(SourceError {
                message: "simulated CM_Register_Notification failure".to_string(),
            })
        }
    }
    assert!(discover_windows_topology(&FailingSource, &mut tracker).is_err());
}

#[test]
fn t37_extent_exceeding_disk_size_flagged() {
    let mut snap = base_snapshot();
    snap.volumes[1].extents[0].extent_length = 70_000_000_000;
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(out.topology.anomalies.iter().any(|a| matches!(
        a,
        WindowsAnomaly::ExtentExceedsDiskSize { disk_number: 1, .. }
    )));
    assert!(
        out.safety[GUID_EXT]
            .flags
            .contains(&WindowsSafetyFlag::UnknownOrIncompleteTopology)
    );
    assert!(!out.safety[GUID_EXT].s2_eligible);
}

#[test]
fn t38_folder_mount_boundary_does_not_false_match_prefix() {
    let mut snap = base_snapshot();
    snap.volumes[0].mount_paths = vec![r"C:\Mount".to_string()];
    snap.windows_system_root = r"C:\Mount2\Windows".to_string();
    snap.pagefile_paths.clear();
    let mut tracker = WindowsSessionTracker::new();
    let out = discover_windows_topology(&InMemoryWindowsSource::new(snap), &mut tracker).unwrap();
    assert!(
        !out.safety[GUID_SYS]
            .flags
            .contains(&WindowsSafetyFlag::WindowsSystemVolume)
    );
    assert!(
        out.topology
            .anomalies
            .iter()
            .any(|a| matches!(a, WindowsAnomaly::UnresolvedSystemRoot(_)))
    );
}

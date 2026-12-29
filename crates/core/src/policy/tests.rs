use crate::policy::{
    ActionPhase, ActiveJob, CleanupAction, CleanupContext, ConsentRecord, Decision,
    InventorySnapshot, MAX_CONSENT_AGE_SECONDS, MIN_RESERVE_BYTES, MappingKind, MappingRecord,
    MediumRecord, PartitionRecord, PartitionRole, Platform, PolicyOperation, PolicyRequest,
    ReasonCode, RuntimeEvent, SafetyClass, TargetSelector, VolumeRecord, evaluate_cleanup,
    evaluate_preflight, evaluate_runtime_event, required_reserve_bytes, sanitize_display_label,
};
use crate::summary::{Evidence, Finding, Operation, Source, State, Verdict};

fn valid_medium() -> MediumRecord {
    MediumRecord {
        id: "med-synth-ok".to_string(),
        session_id: "sess-ok".to_string(),
        generation: 1,
        serial: Some("SYNTH-VALID-001".to_string()),
        wwn: None,
        eui64: None,
        model: Some("SynthFlash USB3".to_string()),
        reported_bytes: Some(64_000_000_000),
        reported_bytes_malformed: false,
        is_external: true,
        is_boot: false,
        is_system: false,
        bridge_identity_trustworthy: true,
    }
}

fn valid_volume() -> VolumeRecord {
    VolumeRecord {
        id: "vol-synth-ok".to_string(),
        medium_ids: vec!["med-synth-ok".to_string()],
        mapping_id: None,
        filesystem: "exfat".to_string(),
        supported_filesystem: true,
        mount_path: "/Volumes/SYNTH_VALID".to_string(),
        has_symlink_or_reparse: false,
        free_bytes: 63_900_000_000,
        has_user_data: false,
    }
}

fn valid_inventory() -> InventorySnapshot {
    InventorySnapshot {
        platform: Platform::MacOs,
        media: vec![valid_medium()],
        partitions: vec![PartitionRecord {
            id: "part-synth-ok-1".to_string(),
            medium_id: "med-synth-ok".to_string(),
            role: PartitionRole::Data,
        }],
        mappings: Vec::new(),
        volumes: vec![valid_volume()],
        active_leases: Vec::new(),
        events_lost: false,
    }
}

fn valid_consent() -> ConsentRecord {
    ConsentRecord {
        token: "consent-synth-ok".to_string(),
        session_id: "sess-ok".to_string(),
        generation: 1,
        age_seconds: 4,
        single_use_remaining: true,
    }
}

#[test]
fn sc_001_device_replacement() {
    let job = ActiveJob {
        job_id: "job-001".to_string(),
        session_id: "sess-001-a".to_string(),
        generation: 1,
        medium_id: "med-synth-sd-a".to_string(),
        volume_id: "vol-synth-sd-a".to_string(),
        owned_files: vec!["0001.h2w".to_string()],
        mismatch_bytes: 0,
    };
    let out = evaluate_runtime_event(
        &job,
        &RuntimeEvent::MediumReplaced {
            new_medium_id: "med-synth-sd-b".to_string(),
            new_session_id: "sess-001-b".to_string(),
            new_generation: 2,
        },
    );
    assert_eq!(out.action_phase, ActionPhase::ActiveStop);
    assert_eq!(out.decision, Decision::StopAndDrain);
    assert_eq!(out.terminal_state, State::Interrupted);
    assert_eq!(out.cleanup_action, CleanupAction::PreserveOnTargetMismatch);
    assert!(out.reasons.contains(&ReasonCode::TargetReplacedDuringOperation));
    assert!(out.reasons.contains(&ReasonCode::GenerationMismatch));
}

#[test]
fn sc_002_duplicate_serials() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Linux;
    let mut med1 = valid_medium();
    med1.id = "med-dup-1".to_string();
    med1.session_id = "sess-dup-1".to_string();
    med1.serial = Some("SYNTH-DUP-0001".to_string());
    let mut med2 = valid_medium();
    med2.id = "med-dup-2".to_string();
    med2.session_id = "sess-dup-2".to_string();
    med2.serial = Some("SYNTH-DUP-0001".to_string());
    inv.media = vec![med1, med2];
    inv.volumes[0].medium_ids = vec!["med-dup-1".to_string()];

    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::Serial("SYNTH-DUP-0001"),
        planned_bytes: Some(4_294_967_296),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.action_phase, ActionPhase::PreFlightRefusal);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.terminal_state, State::Refused);
    assert_eq!(out.cleanup_action, CleanupAction::None);
    assert!(out.reasons.contains(&ReasonCode::AmbiguousDeviceIdentity));
    assert!(out.reasons.contains(&ReasonCode::DuplicateSerialNumber));
    assert!(out.reasons.contains(&ReasonCode::MissingExplicitConsent));
}

#[test]
fn sc_003_missing_identifiers() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Windows;
    inv.media[0].serial = None;
    inv.media[0].wwn = None;
    inv.media[0].eui64 = None;
    inv.media[0].bridge_identity_trustworthy = false;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.action_phase, ActionPhase::PreFlightRefusal);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::UnverifiableBackingIdentity));
    assert!(out.reasons.contains(&ReasonCode::MissingDeviceIdentifiers));
}

#[test]
fn sc_004_system_disk_protection() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Linux;
    inv.media[0].is_external = false;
    inv.media[0].is_boot = true;
    inv.media[0].is_system = true;
    inv.partitions.push(PartitionRecord {
        id: "part-efi".to_string(),
        medium_id: "med-synth-ok".to_string(),
        role: PartitionRole::EfiSystem,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::InternalSystemDiskProtected));
    assert!(out.reasons.contains(&ReasonCode::ProtectedSiblingPartition));
}

#[test]
fn sc_005_external_boot_drive() {
    let mut inv = valid_inventory();
    inv.media[0].is_external = true;
    inv.media[0].is_boot = true;
    inv.media[0].is_system = true;
    inv.volumes[0].has_user_data = true;
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::ExternalBootDiskProtected));
    assert!(out.reasons.contains(&ReasonCode::TargetContainsUserData));
}

#[test]
fn sc_006_protected_sibling_partitions() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Windows;
    inv.partitions.push(PartitionRecord {
        id: "part-recovery".to_string(),
        medium_id: "med-synth-ok".to_string(),
        role: PartitionRole::Recovery,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::ProtectedSiblingPartition));
    assert!(out.reasons.contains(&ReasonCode::MultipleVolumesOnMedium));
}

#[test]
fn sc_007_unknown_topology() {
    let mut inv = valid_inventory();
    inv.media.clear();
    inv.volumes[0].medium_ids.clear();
    inv.volumes[0].mapping_id = Some("map-unknown".to_string());
    inv.mappings.push(MappingRecord {
        id: "map-unknown".to_string(),
        kind: MappingKind::Unknown,
        backing_media_ids: Vec::new(),
        backing_resolved: false,
        shared_allocation_pool: false,
        extent_count: 1,
        is_bind_mount: false,
        is_encrypted: false,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::UnknownStorageTopology));
    assert!(out.reasons.contains(&ReasonCode::UnresolvedPhysicalParent));
}

#[test]
fn sc_008_shared_apfs_container() {
    let mut inv = valid_inventory();
    inv.volumes[0].mapping_id = Some("apfs-shared".to_string());
    inv.mappings.push(MappingRecord {
        id: "apfs-shared".to_string(),
        kind: MappingKind::ApfsSharedContainer,
        backing_media_ids: vec!["med-synth-ok".to_string()],
        backing_resolved: true,
        shared_allocation_pool: true,
        extent_count: 1,
        is_bind_mount: false,
        is_encrypted: false,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(4_294_967_296),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::SharedAllocationPool));
    assert!(out.reasons.contains(&ReasonCode::MultipleVolumesOnMedium));
}

#[test]
fn sc_009_windows_multi_extent() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Windows;
    let mut med2 = valid_medium();
    med2.id = "med-synth-2".to_string();
    med2.serial = Some("SYNTH-VALID-002".to_string());
    inv.media.push(med2);
    inv.volumes[0].medium_ids = vec!["med-synth-ok".to_string(), "med-synth-2".to_string()];
    inv.volumes[0].mapping_id = Some("win-multi".to_string());
    inv.mappings.push(MappingRecord {
        id: "win-multi".to_string(),
        kind: MappingKind::WindowsMultiExtent,
        backing_media_ids: vec!["med-synth-ok".to_string(), "med-synth-2".to_string()],
        backing_resolved: true,
        shared_allocation_pool: false,
        extent_count: 2,
        is_bind_mount: false,
        is_encrypted: false,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(4_294_967_296),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::MultiExtentVolumeUnsupported));
    assert!(out.reasons.contains(&ReasonCode::MultipleBackingMedia));
}

#[test]
fn sc_010_linux_bind_mount() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Linux;
    inv.media[0].is_external = false;
    inv.media[0].is_system = true;
    inv.volumes[0].mapping_id = Some("bind-10".to_string());
    inv.mappings.push(MappingRecord {
        id: "bind-10".to_string(),
        kind: MappingKind::BindMount,
        backing_media_ids: vec!["med-synth-ok".to_string()],
        backing_resolved: true,
        shared_allocation_pool: false,
        extent_count: 1,
        is_bind_mount: true,
        is_encrypted: false,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::BindMountRejected));
    assert!(out.reasons.contains(&ReasonCode::MountCrossingOrAlias));
    assert!(out.reasons.contains(&ReasonCode::InternalSystemDiskProtected));
}

#[test]
fn sc_011_encrypted_mapping() {
    let mut inv = valid_inventory();
    inv.platform = Platform::Linux;
    inv.volumes[0].mapping_id = Some("dmcrypt-11".to_string());
    inv.mappings.push(MappingRecord {
        id: "dmcrypt-11".to_string(),
        kind: MappingKind::DmCrypt,
        backing_media_ids: vec!["med-synth-ok".to_string()],
        backing_resolved: true,
        shared_allocation_pool: false,
        extent_count: 1,
        is_bind_mount: false,
        is_encrypted: true,
    });
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(4_294_967_296),
        consent: None,
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::EncryptedMappingInspectionOnly));
}

#[test]
fn sc_012_expired_consent() {
    let inv = valid_inventory();
    let mut consent = valid_consent();
    consent.age_seconds = MAX_CONSENT_AGE_SECONDS + 1;
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.action_phase, ActionPhase::PreFlightRefusal);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::ConsentExpired]);
}

#[test]
fn sc_013_unexpected_disconnection() {
    let job = ActiveJob {
        job_id: "job-013".to_string(),
        session_id: "sess-013".to_string(),
        generation: 1,
        medium_id: "med-013".to_string(),
        volume_id: "vol-013".to_string(),
        owned_files: vec!["0001.h2w".to_string()],
        mismatch_bytes: 0,
    };
    let out = evaluate_runtime_event(&job, &RuntimeEvent::DeviceDisconnected);
    assert_eq!(out.action_phase, ActionPhase::ActiveStop);
    assert_eq!(out.decision, Decision::StopAndDrain);
    assert_eq!(out.terminal_state, State::Interrupted);
    assert_eq!(out.cleanup_action, CleanupAction::PreserveOnTargetMismatch);
    assert_eq!(out.reasons, vec![ReasonCode::UnexpectedDeviceLoss]);
}

#[test]
fn sc_014_cancellation_during_writes() {
    let job = ActiveJob {
        job_id: "job-014".to_string(),
        session_id: "sess-014".to_string(),
        generation: 1,
        medium_id: "med-014".to_string(),
        volume_id: "vol-014".to_string(),
        owned_files: vec!["0001.h2w".to_string()],
        mismatch_bytes: 1,
    };
    let out = evaluate_runtime_event(&job, &RuntimeEvent::CancelRequested);
    assert_eq!(out.action_phase, ActionPhase::ActiveStop);
    assert_eq!(out.decision, Decision::StopAndDrain);
    assert_eq!(out.terminal_state, State::Cancelled);
    assert_eq!(out.cleanup_action, CleanupAction::DeleteRecordedOwnedOnly);
    assert!(out.reasons.contains(&ReasonCode::OperatorCancelled));
    assert!(out.reasons.contains(&ReasonCode::DataMismatchDetected));
}

#[test]
fn sc_015_interrupted_cleanup() {
    let out = evaluate_cleanup(&CleanupContext {
        target_verified: true,
        session_matches: true,
        generation_matches: true,
        restarted_after_crash: true,
        recorded_owned_files: vec![
            "0001.h2w".to_string(),
            "0002.h2w".to_string(),
            "0003.h2w".to_string(),
            "0004.h2w".to_string(),
        ],
        observed_files: vec![
            "0003.h2w".to_string(),
            "0004.h2w".to_string(),
            "extra.tmp".to_string(),
        ],
    });
    assert_eq!(out.action_phase, ActionPhase::CleanupPreserve);
    assert_eq!(out.decision, Decision::StopAndDrain);
    assert_eq!(out.terminal_state, State::Interrupted);
    assert_eq!(out.cleanup_action, CleanupAction::PreserveAmbiguousFiles);
    assert!(out.reasons.contains(&ReasonCode::InterruptedCleanupAmbiguousLeftovers));
    assert!(out.reasons.contains(&ReasonCode::RestartInvalidatedConsent));
}

#[test]
fn sc_016_insufficient_space() {
    let mut inv = valid_inventory();
    inv.media[0].reported_bytes = Some(2_000_000_000);
    inv.volumes[0].free_bytes = 1_073_741_824;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(
        out.reasons,
        vec![ReasonCode::InsufficientFreeSpaceAfterReserve]
    );
}

#[test]
fn sc_017_concurrent_operations() {
    let mut inv = valid_inventory();
    inv.active_leases = vec!["phys:med-synth-ok:job-a".to_string()];
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(4_294_967_296),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::ConcurrentJobLeaseActive]);
}

#[test]
fn sc_018_malformed_metadata() {
    let mut inv = valid_inventory();
    inv.media[0].reported_bytes = None;
    inv.media[0].reported_bytes_malformed = true;
    inv.media[0].model = Some("<script>alert(1)</script>\u{0007}\u{001b}[2J".to_string());
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::MalformedDeviceMetadata));
    assert!(out.reasons.contains(&ReasonCode::InvalidReportedCapacity));
}

#[test]
fn sc_019_lost_device_events() {
    let mut inv = valid_inventory();
    inv.events_lost = true;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(4_294_967_296),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::DeviceEventsLost));
    assert!(out.reasons.contains(&ReasonCode::TopologyRescanRequired));
}

#[test]
fn sc_020_valid_eligible_device() {
    let inv = valid_inventory();
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(4_294_967_296),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.action_phase, ActionPhase::Allow);
    assert_eq!(out.decision, Decision::Allow);
    assert_eq!(out.terminal_state, State::Completed);
    assert_eq!(out.cleanup_action, CleanupAction::DeleteRecordedOwnedOnly);
    assert!(out.reasons.is_empty());
    assert!(out.is_simulation_only());
}

// --- Single-variable controls with valid consent on unsafe targets ---

#[test]
fn control_valid_consent_on_system_disk_refuses() {
    let mut inv = valid_inventory();
    inv.media[0].is_external = false;
    inv.media[0].is_system = true;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::InternalSystemDiskProtected]);
}

#[test]
fn control_valid_consent_on_external_boot_refuses() {
    let mut inv = valid_inventory();
    inv.media[0].is_boot = true;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::ExternalBootDiskProtected]);
}

#[test]
fn control_valid_consent_on_user_data_refuses() {
    let mut inv = valid_inventory();
    inv.volumes[0].has_user_data = true;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::TargetContainsUserData]);
}

#[test]
fn control_valid_consent_on_symlink_or_reparse_refuses() {
    let mut inv = valid_inventory();
    inv.volumes[0].has_symlink_or_reparse = true;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::SymlinkOrReparseRejected]);
}

#[test]
fn control_valid_consent_on_unsupported_filesystem_refuses() {
    let mut inv = valid_inventory();
    inv.volumes[0].supported_filesystem = false;
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::UnsupportedFilesystem]);
}

#[test]
fn control_valid_consent_on_encrypted_mapping_refuses() {
    let mut inv = valid_inventory();
    inv.volumes[0].mapping_id = Some("enc".to_string());
    inv.mappings.push(MappingRecord {
        id: "enc".to_string(),
        kind: MappingKind::DmCrypt,
        backing_media_ids: vec!["med-synth-ok".to_string()],
        backing_resolved: true,
        shared_allocation_pool: false,
        extent_count: 1,
        is_bind_mount: false,
        is_encrypted: true,
    });
    let consent = valid_consent();
    let req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-synth-ok"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(out.reasons, vec![ReasonCode::EncryptedMappingInspectionOnly]);
}

// --- Boundary and integration checks ---

#[test]
fn consent_expiry_and_generation_boundaries() {
    let inv = valid_inventory();
    let eval_with = |consent: &ConsentRecord| {
        let req = PolicyRequest {
            safety_class: SafetyClass::S2,
            operation: PolicyOperation::Verify,
            target: TargetSelector::VolumeId("vol-synth-ok"),
            planned_bytes: Some(1_073_741_824),
            consent: Some(consent),
        };
        evaluate_preflight(&inv, &req)
    };

    let mut at_limit = valid_consent();
    at_limit.age_seconds = MAX_CONSENT_AGE_SECONDS;
    assert_eq!(eval_with(&at_limit).decision, Decision::Allow);

    let mut expired = valid_consent();
    expired.age_seconds = MAX_CONSENT_AGE_SECONDS + 1;
    assert_eq!(eval_with(&expired).decision, Decision::Refuse);

    let mut stale = valid_consent();
    stale.age_seconds = 1;
    stale.generation = 2;
    assert_eq!(eval_with(&stale).reasons, vec![ReasonCode::GenerationMismatch]);

    let mut reused = valid_consent();
    reused.single_use_remaining = false;
    assert_eq!(eval_with(&reused).reasons, vec![ReasonCode::MissingExplicitConsent]);
}

#[test]
fn reserve_calculation_boundaries_and_u64_max() {
    assert_eq!(required_reserve_bytes(0), MIN_RESERVE_BYTES);
    assert_eq!(required_reserve_bytes(1_073_741_824), MIN_RESERVE_BYTES);
    assert_eq!(required_reserve_bytes(64_000_000_000), 3_200_000_000);
    // Overflow-free on u64::MAX
    let max_res = required_reserve_bytes(u64::MAX);
    assert!(max_res > MIN_RESERVE_BYTES);
}

#[test]
fn cancellation_after_corruption_preserves_unsafe_verdict_in_summary() {
    let job = ActiveJob {
        job_id: "job-corrupt".to_string(),
        session_id: "sess-ok".to_string(),
        generation: 1,
        medium_id: "med-synth-ok".to_string(),
        volume_id: "vol-synth-ok".to_string(),
        owned_files: vec!["0001.h2w".to_string()],
        mismatch_bytes: 1,
    };
    let policy_out = evaluate_runtime_event(&job, &RuntimeEvent::CancelRequested);
    assert_eq!(policy_out.terminal_state, State::Cancelled);
    assert_eq!(policy_out.cleanup_action, CleanupAction::DeleteRecordedOwnedOnly);

    let summary = Evidence {
        source: Source::Fixture,
        operation: Operation::Verify,
        state: policy_out.terminal_state,
        reported_bytes: Some(64_000_000_000),
        planned_bytes: Some(1_073_741_824),
        verified_bytes: 4095,
        mismatch_bytes: 1,
        findings: vec![Finding::DataMismatch],
    }
    .evaluate()
    .expect("valid cancelled-with-mismatch evidence");
    assert_eq!(summary.verdict(), Verdict::Unsafe);
}

#[test]
fn safe_cleanup_allows_only_verified_recorded_files() {
    let ok = evaluate_cleanup(&CleanupContext {
        target_verified: true,
        session_matches: true,
        generation_matches: true,
        restarted_after_crash: false,
        recorded_owned_files: vec!["0001.h2w".to_string()],
        observed_files: vec!["0001.h2w".to_string()],
    });
    assert_eq!(ok.decision, Decision::Allow);
    assert_eq!(ok.cleanup_action, CleanupAction::DeleteRecordedOwnedOnly);

    let mismatch = evaluate_cleanup(&CleanupContext {
        target_verified: true,
        session_matches: true,
        generation_matches: false,
        restarted_after_crash: false,
        recorded_owned_files: vec!["0001.h2w".to_string()],
        observed_files: vec!["0001.h2w".to_string()],
    });
    assert_eq!(mismatch.action_phase, ActionPhase::CleanupPreserve);
    assert_eq!(mismatch.cleanup_action, CleanupAction::PreserveOnTargetMismatch);
}

#[test]
fn malformed_label_sanitization_escapes_control_and_markup() {
    let escaped = sanitize_display_label("<script>\u{0007}\u{001b}[31m&");
    assert!(!escaped.contains('<'));
    assert!(!escaped.contains('>'));
    assert!(!escaped.contains('\u{0007}'));
    assert!(!escaped.contains('\u{001b}'));
    assert!(escaped.contains("&lt;script&gt;"));
    assert!(escaped.contains("\\u{0007}"));
}

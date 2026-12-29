//! Integration tests for `flashscope_core::policy`.
//! All tests run on synthetic in-memory data; no OS calls, hardware, or real I/O.

use flashscope_core::policy::*;
use flashscope_core::summary::{Evidence, Finding, Operation, Source, State, Verdict};

fn base_medium() -> MediumRecord {
    MediumRecord {
        id: "med-int-1".to_string(),
        session_id: "sess-int-1".to_string(),
        generation: 1,
        serial: Some("SYNTH-INT-001".to_string()),
        wwn: None,
        eui64: None,
        model: Some("SynthUSB3".to_string()),
        reported_bytes: Some(64_000_000_000),
        reported_bytes_malformed: false,
        is_external: true,
        is_boot: false,
        is_system: false,
        bridge_identity_trustworthy: true,
    }
}

fn base_volume() -> VolumeRecord {
    VolumeRecord {
        id: "vol-int-1".to_string(),
        medium_ids: vec!["med-int-1".to_string()],
        mapping_id: None,
        filesystem: "exfat".to_string(),
        supported_filesystem: true,
        mount_path: "/Volumes/SYNTH_INT".to_string(),
        has_symlink_or_reparse: false,
        free_bytes: 63_900_000_000,
        has_user_data: false,
    }
}

fn base_inventory() -> InventorySnapshot {
    InventorySnapshot {
        platform: Platform::MacOs,
        media: vec![base_medium()],
        partitions: vec![PartitionRecord {
            id: "part-int-1".to_string(),
            medium_id: "med-int-1".to_string(),
            role: PartitionRole::Data,
        }],
        mappings: Vec::new(),
        volumes: vec![base_volume()],
        active_leases: Vec::new(),
        events_lost: false,
    }
}

fn base_consent() -> ConsentRecord {
    ConsentRecord {
        token: "consent-int-1".to_string(),
        session_id: "sess-int-1".to_string(),
        generation: 1,
        age_seconds: 10,
        single_use_remaining: true,
    }
}

#[test]
fn isolated_refusals_with_otherwise_valid_consent() {
    let consent = base_consent();
    let base_req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-int-1"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };

    // 1. Protected sibling partition alone (with valid consent)
    let mut inv = base_inventory();
    inv.partitions.push(PartitionRecord {
        id: "part-recovery".to_string(),
        medium_id: "med-int-1".to_string(),
        role: PartitionRole::Recovery,
    });
    let out = evaluate_preflight(&inv, &base_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::ProtectedSiblingPartition));

    // 2. Unknown topology alone (with valid consent)
    let mut inv = base_inventory();
    inv.volumes[0].mapping_id = Some("map-unk".to_string());
    inv.mappings.push(MappingRecord {
        id: "map-unk".to_string(),
        kind: MappingKind::Unknown,
        backing_media_ids: vec!["med-int-1".to_string()],
        backing_resolved: false,
        shared_allocation_pool: false,
        extent_count: 1,
        is_bind_mount: false,
        is_encrypted: false,
    });
    let out = evaluate_preflight(&inv, &base_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::UnknownStorageTopology));

    // 3. Shared APFS container alone (with valid consent)
    let mut inv = base_inventory();
    inv.volumes[0].mapping_id = Some("apfs-1".to_string());
    inv.mappings.push(MappingRecord {
        id: "apfs-1".to_string(),
        kind: MappingKind::ApfsSharedContainer,
        backing_media_ids: vec!["med-int-1".to_string()],
        backing_resolved: true,
        shared_allocation_pool: true,
        extent_count: 1,
        is_bind_mount: false,
        is_encrypted: false,
    });
    let out = evaluate_preflight(&inv, &base_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::SharedAllocationPool));

    // 4. Windows multi-extent alone (with valid consent)
    let mut inv = base_inventory();
    let mut med2 = base_medium();
    med2.id = "med-int-2".to_string();
    med2.serial = Some("SYNTH-INT-002".to_string());
    inv.media.push(med2);
    inv.volumes[0].medium_ids = vec!["med-int-1".to_string(), "med-int-2".to_string()];
    inv.volumes[0].mapping_id = Some("multi-1".to_string());
    inv.mappings.push(MappingRecord {
        id: "multi-1".to_string(),
        kind: MappingKind::WindowsMultiExtent,
        backing_media_ids: vec!["med-int-1".to_string(), "med-int-2".to_string()],
        backing_resolved: true,
        shared_allocation_pool: false,
        extent_count: 2,
        is_bind_mount: false,
        is_encrypted: false,
    });
    let out = evaluate_preflight(&inv, &base_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(
        out.reasons
            .contains(&ReasonCode::MultiExtentVolumeUnsupported)
    );

    // 5. Linux bind mount alone (with valid consent)
    let mut inv = base_inventory();
    inv.volumes[0].mapping_id = Some("bind-1".to_string());
    inv.mappings.push(MappingRecord {
        id: "bind-1".to_string(),
        kind: MappingKind::BindMount,
        backing_media_ids: vec!["med-int-1".to_string()],
        backing_resolved: true,
        shared_allocation_pool: false,
        extent_count: 1,
        is_bind_mount: true,
        is_encrypted: false,
    });
    let out = evaluate_preflight(&inv, &base_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::BindMountRejected));

    // 6. Duplicate serials alone (with valid consent)
    let mut inv = base_inventory();
    let mut dup = base_medium();
    dup.id = "med-dup-2".to_string();
    dup.session_id = "sess-dup-2".to_string();
    inv.media.push(dup);
    let out = evaluate_preflight(&inv, &base_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::DuplicateSerialNumber));
}

#[test]
fn consent_expiry_boundaries_before_at_and_after() {
    let inv = base_inventory();

    for (age, expected_decision) in [
        (MAX_CONSENT_AGE_SECONDS - 1, Decision::Allow),
        (MAX_CONSENT_AGE_SECONDS, Decision::Refuse),
        (MAX_CONSENT_AGE_SECONDS + 1, Decision::Refuse),
    ] {
        let mut consent = base_consent();
        consent.age_seconds = age;
        let req = PolicyRequest {
            safety_class: SafetyClass::S2,
            operation: PolicyOperation::Verify,
            target: TargetSelector::VolumeId("vol-int-1"),
            planned_bytes: Some(1_073_741_824),
            consent: Some(&consent),
        };
        let out = evaluate_preflight(&inv, &req);
        assert_eq!(out.decision, expected_decision, "age_seconds={age}");
        if expected_decision == Decision::Allow {
            assert!(out.is_simulation_only());
        } else {
            assert_eq!(out.reasons, vec![ReasonCode::ConsentExpired]);
        }
    }
}

#[test]
fn unresolved_target_still_reports_expired_consent() {
    let inv = base_inventory();
    let mut consent = base_consent();
    consent.age_seconds = MAX_CONSENT_AGE_SECONDS;
    let request = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("absent"),
        planned_bytes: Some(1_073_741_824),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &request);
    assert_eq!(out.decision, Decision::Refuse);
    assert!(out.reasons.contains(&ReasonCode::ConsentExpired));
}

#[test]
fn zero_and_max_byte_counts_and_overflow_safety() {
    let inv = base_inventory();
    let consent = base_consent();

    // Zero planned bytes refused
    let zero_req = PolicyRequest {
        safety_class: SafetyClass::S2,
        operation: PolicyOperation::Verify,
        target: TargetSelector::VolumeId("vol-int-1"),
        planned_bytes: Some(0),
        consent: Some(&consent),
    };
    let out = evaluate_preflight(&inv, &zero_req);
    assert_eq!(out.decision, Decision::Refuse);
    assert_eq!(
        out.reasons,
        vec![ReasonCode::InsufficientFreeSpaceAfterReserve]
    );

    // Maximum u64 reserve calculation never overflows
    assert_eq!(required_reserve_bytes(0), MIN_RESERVE_BYTES);
    let max_reserve = required_reserve_bytes(u64::MAX);
    assert!(max_reserve >= MIN_RESERVE_BYTES);
}

#[test]
fn reconnection_at_same_mount_path_stops_and_preserves() {
    let job = ActiveJob {
        job_id: "job-reconnect".to_string(),
        session_id: "sess-int-1".to_string(),
        generation: 1,
        medium_id: "med-int-1".to_string(),
        volume_id: "vol-int-1".to_string(),
        owned_files: vec!["0001.h2w".to_string()],
        mismatch_bytes: 0,
    };
    let out = evaluate_runtime_event(
        &job,
        &RuntimeEvent::MediumReplaced {
            new_medium_id: "med-int-new".to_string(),
            new_session_id: "sess-int-2".to_string(),
            new_generation: 2,
        },
    );
    assert_eq!(out.action_phase, ActionPhase::ActiveStop);
    assert_eq!(out.decision, Decision::StopAndDrain);
    assert_eq!(out.terminal_state, State::Interrupted);
    assert_eq!(out.cleanup_action, CleanupAction::PreserveOnTargetMismatch);
}

#[test]
fn cancellation_after_corruption_and_ambiguous_cleanup() {
    let job = ActiveJob {
        job_id: "job-corr".to_string(),
        session_id: "sess-int-1".to_string(),
        generation: 1,
        medium_id: "med-int-1".to_string(),
        volume_id: "vol-int-1".to_string(),
        owned_files: vec!["0001.h2w".to_string()],
        mismatch_bytes: 16,
    };
    let cancel = evaluate_runtime_event(&job, &RuntimeEvent::CancelRequested);
    assert_eq!(cancel.terminal_state, State::Cancelled);
    assert!(cancel.reasons.contains(&ReasonCode::DataMismatchDetected));

    let summary = Evidence {
        source: Source::Fixture,
        operation: Operation::Verify,
        state: cancel.terminal_state,
        reported_bytes: Some(64_000_000_000),
        planned_bytes: Some(1_073_741_824),
        verified_bytes: 4096,
        mismatch_bytes: 16,
        findings: vec![Finding::DataMismatch],
    }
    .evaluate()
    .expect("valid summary");
    assert_eq!(summary.verdict(), Verdict::Unsafe);

    let cleanup = evaluate_cleanup(&CleanupContext {
        target_verified: true,
        session_matches: true,
        generation_matches: true,
        restarted_after_crash: false,
        recorded_owned_files: vec!["0001.h2w".to_string()],
        observed_files: vec!["0001.h2w".to_string(), "user.txt".to_string()],
    });
    assert_eq!(cleanup.action_phase, ActionPhase::CleanupPreserve);
    assert_eq!(
        cleanup.cleanup_action,
        CleanupAction::PreserveAmbiguousFiles
    );
}

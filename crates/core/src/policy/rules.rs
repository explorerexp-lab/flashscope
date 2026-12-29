//! Pure safety policy evaluation rules for FS-005.
//! Uses only `std` and `crate::summary::State`. No I/O, no OS calls, no verdict calculation.

use crate::policy::types::{
    ActionPhase, ActiveJob, CleanupAction, CleanupContext, Decision, InventorySnapshot,
    MappingKind, MediumRecord, PartitionRole, PolicyOperation, PolicyOutcome, PolicyRequest,
    ReasonCode, RuntimeEvent, SafetyClass, TargetSelector, VolumeRecord,
};
use crate::policy::types::{MAX_CONSENT_AGE_SECONDS, MIN_RESERVE_BYTES};
use crate::summary::State;

fn push_reason(reasons: &mut Vec<ReasonCode>, code: ReasonCode) {
    if !reasons.contains(&code) {
        reasons.push(code);
    }
}

/// Compute mandatory free-space reserve: `max(256 MiB, ceil(5% of free_bytes))`.
/// Uses overflow-free integer arithmetic across the full `u64` range.
pub fn required_reserve_bytes(free_bytes: u64) -> u64 {
    let five_percent = (free_bytes / 100)
        .saturating_mul(5)
        .saturating_add(((free_bytes % 100) * 5).div_ceil(100));
    MIN_RESERVE_BYTES.max(five_percent)
}

/// Escape control characters and markup for safe local display of untrusted device strings.
/// Redacted exports must omit raw labels and serials altogether.
pub fn sanitize_display_label(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            c if c.is_control() => {
                out.push_str(&format!("\\u{{{:04x}}}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Evaluate pre-flight eligibility for an operation against a synthetic inventory snapshot.
pub fn evaluate_preflight(
    inventory: &InventorySnapshot,
    request: &PolicyRequest<'_>,
) -> PolicyOutcome {
    if request.operation == PolicyOperation::CleanupRecovery {
        return PolicyOutcome::new(
            ActionPhase::CleanupPreserve,
            Decision::StopAndDrain,
            State::Interrupted,
            vec![
                ReasonCode::InterruptedCleanupAmbiguousLeftovers,
                ReasonCode::RestartInvalidatedConsent,
            ],
            CleanupAction::PreserveAmbiguousFiles,
        );
    }

    if request.safety_class != SafetyClass::S2 {
        return PolicyOutcome::new(
            ActionPhase::Allow,
            Decision::Allow,
            State::Completed,
            Vec::new(),
            CleanupAction::None,
        );
    }

    let mut reasons = Vec::new();

    if inventory.events_lost {
        push_reason(&mut reasons, ReasonCode::DeviceEventsLost);
        push_reason(&mut reasons, ReasonCode::TopologyRescanRequired);
    }

    let resolved_volume = resolve_target_volume(inventory, request.target, &mut reasons);

    if let Some(vol) = resolved_volume {
        evaluate_volume_and_mapping(inventory, vol, &mut reasons);
        let medium = resolve_single_medium(inventory, vol, &mut reasons);
        if let Some(med) = medium {
            evaluate_medium(inventory, med, &mut reasons);
            evaluate_space_and_consent(vol, med, request, &mut reasons);
        } else {
            evaluate_consent_without_medium(request, &mut reasons);
        }
    } else {
        evaluate_consent_without_medium(request, &mut reasons);
    }

    if reasons.is_empty() {
        PolicyOutcome::new(
            ActionPhase::Allow,
            Decision::Allow,
            State::Completed,
            reasons,
            CleanupAction::DeleteRecordedOwnedOnly,
        )
    } else {
        PolicyOutcome::new(
            ActionPhase::PreFlightRefusal,
            Decision::Refuse,
            State::Refused,
            reasons,
            CleanupAction::None,
        )
    }
}

fn resolve_target_volume<'a>(
    inventory: &'a InventorySnapshot,
    target: TargetSelector<'_>,
    reasons: &mut Vec<ReasonCode>,
) -> Option<&'a VolumeRecord> {
    match target {
        TargetSelector::VolumeId(vol_id) => {
            let found = inventory.volumes.iter().find(|v| v.id == vol_id);
            if found.is_none() {
                push_reason(reasons, ReasonCode::UnknownStorageTopology);
                push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
            }
            found
        }
        TargetSelector::Serial(serial) => {
            let matching_media: Vec<&MediumRecord> = inventory
                .media
                .iter()
                .filter(|m| m.serial.as_deref() == Some(serial))
                .collect();
            if matching_media.len() > 1 {
                push_reason(reasons, ReasonCode::AmbiguousDeviceIdentity);
                push_reason(reasons, ReasonCode::DuplicateSerialNumber);
                return None;
            }
            let Some(med) = matching_media.first() else {
                push_reason(reasons, ReasonCode::UnknownStorageTopology);
                push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
                return None;
            };
            let matching_vols: Vec<&VolumeRecord> = inventory
                .volumes
                .iter()
                .filter(|v| v.medium_ids.iter().any(|id| id == &med.id))
                .collect();
            if matching_vols.len() > 1 {
                push_reason(reasons, ReasonCode::MultipleVolumesOnMedium);
                return None;
            }
            if matching_vols.is_empty() {
                push_reason(reasons, ReasonCode::UnknownStorageTopology);
                push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
                return None;
            }
            Some(matching_vols[0])
        }
    }
}

fn evaluate_volume_and_mapping(
    inventory: &InventorySnapshot,
    vol: &VolumeRecord,
    reasons: &mut Vec<ReasonCode>,
) {
    if vol.has_symlink_or_reparse {
        push_reason(reasons, ReasonCode::SymlinkOrReparseRejected);
    }
    if !vol.supported_filesystem {
        push_reason(reasons, ReasonCode::UnsupportedFilesystem);
    }
    if vol.has_user_data {
        push_reason(reasons, ReasonCode::TargetContainsUserData);
    }

    if let Some(mapping_id) = &vol.mapping_id {
        let Some(mapping) = inventory.mappings.iter().find(|m| &m.id == mapping_id) else {
            push_reason(reasons, ReasonCode::UnknownStorageTopology);
            push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
            return;
        };

        if !mapping.backing_resolved || mapping.kind == MappingKind::Unknown {
            push_reason(reasons, ReasonCode::UnknownStorageTopology);
            push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
        }
        if mapping.shared_allocation_pool || mapping.kind == MappingKind::ApfsSharedContainer {
            push_reason(reasons, ReasonCode::SharedAllocationPool);
            push_reason(reasons, ReasonCode::MultipleVolumesOnMedium);
        }
        if mapping.extent_count > 1 || mapping.kind == MappingKind::WindowsMultiExtent {
            push_reason(reasons, ReasonCode::MultiExtentVolumeUnsupported);
            push_reason(reasons, ReasonCode::MultipleBackingMedia);
        }
        if mapping.is_bind_mount || mapping.kind == MappingKind::BindMount {
            push_reason(reasons, ReasonCode::BindMountRejected);
            push_reason(reasons, ReasonCode::MountCrossingOrAlias);
        }
        if mapping.is_encrypted || mapping.kind == MappingKind::DmCrypt {
            push_reason(reasons, ReasonCode::EncryptedMappingInspectionOnly);
        }
        if mapping.backing_media_ids.len() > 1 {
            push_reason(reasons, ReasonCode::MultipleBackingMedia);
        } else if mapping.backing_media_ids.is_empty() {
            push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
        }
    }
}

fn resolve_single_medium<'a>(
    inventory: &'a InventorySnapshot,
    vol: &VolumeRecord,
    reasons: &mut Vec<ReasonCode>,
) -> Option<&'a MediumRecord> {
    if vol.medium_ids.is_empty() {
        push_reason(reasons, ReasonCode::UnknownStorageTopology);
        push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
        return None;
    }
    if vol.medium_ids.len() > 1 {
        push_reason(reasons, ReasonCode::MultipleBackingMedia);
        return None;
    }
    let med_id = &vol.medium_ids[0];
    let found = inventory.media.iter().find(|m| &m.id == med_id);
    if found.is_none() {
        push_reason(reasons, ReasonCode::UnknownStorageTopology);
        push_reason(reasons, ReasonCode::UnresolvedPhysicalParent);
    }
    found
}

fn evaluate_medium(
    inventory: &InventorySnapshot,
    medium: &MediumRecord,
    reasons: &mut Vec<ReasonCode>,
) {
    if let Some(serial) = &medium.serial {
        let dup_count = inventory
            .media
            .iter()
            .filter(|m| m.serial.as_deref() == Some(serial.as_str()))
            .count();
        if dup_count > 1 {
            push_reason(reasons, ReasonCode::AmbiguousDeviceIdentity);
            push_reason(reasons, ReasonCode::DuplicateSerialNumber);
        }
    }

    let missing_all_ids = medium.serial.is_none() && medium.wwn.is_none() && medium.eui64.is_none();
    if missing_all_ids || !medium.bridge_identity_trustworthy {
        push_reason(reasons, ReasonCode::UnverifiableBackingIdentity);
        push_reason(reasons, ReasonCode::MissingDeviceIdentifiers);
    }

    if medium.reported_bytes_malformed || medium.reported_bytes.is_none() {
        push_reason(reasons, ReasonCode::MalformedDeviceMetadata);
        push_reason(reasons, ReasonCode::InvalidReportedCapacity);
    }

    if !medium.is_external || medium.is_system {
        push_reason(reasons, ReasonCode::InternalSystemDiskProtected);
    }
    if medium.is_external && medium.is_boot {
        push_reason(reasons, ReasonCode::ExternalBootDiskProtected);
    }

    let medium_partitions: Vec<_> = inventory
        .partitions
        .iter()
        .filter(|p| p.medium_id == medium.id)
        .collect();
    if medium_partitions.iter().any(|p| {
        matches!(
            p.role,
            PartitionRole::EfiSystem
                | PartitionRole::RootOs
                | PartitionRole::Recovery
                | PartitionRole::Swap
                | PartitionRole::DatabaseOrLog
                | PartitionRole::Unknown
        )
    }) {
        push_reason(reasons, ReasonCode::ProtectedSiblingPartition);
    }

    let medium_volumes = inventory
        .volumes
        .iter()
        .filter(|v| v.medium_ids.iter().any(|id| id == &medium.id))
        .count();
    if medium_partitions.len() > 1 || medium_volumes > 1 {
        push_reason(reasons, ReasonCode::MultipleVolumesOnMedium);
    }

    let lease_exact = format!("phys:{}", medium.id);
    let lease_prefix = format!("phys:{}:", medium.id);
    if inventory
        .active_leases
        .iter()
        .any(|l| l == &medium.id || l == &lease_exact || l.starts_with(&lease_prefix))
    {
        push_reason(reasons, ReasonCode::ConcurrentJobLeaseActive);
    }
}

fn evaluate_space_and_consent(
    vol: &VolumeRecord,
    medium: &MediumRecord,
    request: &PolicyRequest<'_>,
    reasons: &mut Vec<ReasonCode>,
) {
    if let Some(plan) = request.planned_bytes {
        let reserve = required_reserve_bytes(vol.free_bytes);
        let fits_free = plan > 0
            && vol.free_bytes >= reserve
            && plan <= vol.free_bytes - reserve
            && medium.reported_bytes.is_none_or(|rep| plan <= rep);
        if !fits_free {
            push_reason(reasons, ReasonCode::InsufficientFreeSpaceAfterReserve);
        }
    }

    match request.consent {
        None => push_reason(reasons, ReasonCode::MissingExplicitConsent),
        Some(consent) => {
            if !consent.single_use_remaining {
                push_reason(reasons, ReasonCode::MissingExplicitConsent);
            }
            if consent.age_seconds >= MAX_CONSENT_AGE_SECONDS {
                push_reason(reasons, ReasonCode::ConsentExpired);
            }
            if consent.session_id != medium.session_id || consent.generation != medium.generation {
                push_reason(reasons, ReasonCode::GenerationMismatch);
            }
        }
    }
}

fn evaluate_consent_without_medium(request: &PolicyRequest<'_>, reasons: &mut Vec<ReasonCode>) {
    match request.consent {
        None => push_reason(reasons, ReasonCode::MissingExplicitConsent),
        Some(consent) => {
            if !consent.single_use_remaining {
                push_reason(reasons, ReasonCode::MissingExplicitConsent);
            }
            if consent.age_seconds >= MAX_CONSENT_AGE_SECONDS {
                push_reason(reasons, ReasonCode::ConsentExpired);
            }
        }
    }
}

/// Evaluate a runtime event occurring while a job is active.
pub fn evaluate_runtime_event(job: &ActiveJob, event: &RuntimeEvent) -> PolicyOutcome {
    match event {
        RuntimeEvent::MediumReplaced {
            new_medium_id,
            new_session_id,
            new_generation,
        } => {
            if new_medium_id != &job.medium_id
                || new_session_id != &job.session_id
                || *new_generation != job.generation
            {
                PolicyOutcome::new(
                    ActionPhase::ActiveStop,
                    Decision::StopAndDrain,
                    State::Interrupted,
                    vec![
                        ReasonCode::TargetReplacedDuringOperation,
                        ReasonCode::GenerationMismatch,
                    ],
                    CleanupAction::PreserveOnTargetMismatch,
                )
            } else {
                PolicyOutcome::new(
                    ActionPhase::Allow,
                    Decision::Allow,
                    State::Completed,
                    Vec::new(),
                    CleanupAction::DeleteRecordedOwnedOnly,
                )
            }
        }
        RuntimeEvent::DeviceDisconnected => PolicyOutcome::new(
            ActionPhase::ActiveStop,
            Decision::StopAndDrain,
            State::Interrupted,
            vec![ReasonCode::UnexpectedDeviceLoss],
            CleanupAction::PreserveOnTargetMismatch,
        ),
        RuntimeEvent::DeviceEventsLost => PolicyOutcome::new(
            ActionPhase::ActiveStop,
            Decision::StopAndDrain,
            State::Interrupted,
            vec![
                ReasonCode::DeviceEventsLost,
                ReasonCode::TopologyRescanRequired,
            ],
            CleanupAction::PreserveOnTargetMismatch,
        ),
        RuntimeEvent::LowSpaceDetected => PolicyOutcome::new(
            ActionPhase::ActiveStop,
            Decision::StopAndDrain,
            State::Failed,
            vec![ReasonCode::InsufficientFreeSpaceAfterReserve],
            CleanupAction::DeleteRecordedOwnedOnly,
        ),
        RuntimeEvent::CancelRequested => {
            let mut reasons = vec![ReasonCode::OperatorCancelled];
            if job.mismatch_bytes > 0 {
                reasons.push(ReasonCode::DataMismatchDetected);
            }
            PolicyOutcome::new(
                ActionPhase::ActiveStop,
                Decision::StopAndDrain,
                State::Cancelled,
                reasons,
                CleanupAction::DeleteRecordedOwnedOnly,
            )
        }
    }
}

/// Evaluate whether post-run or post-restart cleanup may delete recorded owned files.
pub fn evaluate_cleanup(ctx: &CleanupContext) -> PolicyOutcome {
    if ctx.restarted_after_crash {
        return PolicyOutcome::new(
            ActionPhase::CleanupPreserve,
            Decision::StopAndDrain,
            State::Interrupted,
            vec![
                ReasonCode::InterruptedCleanupAmbiguousLeftovers,
                ReasonCode::RestartInvalidatedConsent,
            ],
            CleanupAction::PreserveAmbiguousFiles,
        );
    }

    if !ctx.target_verified || !ctx.session_matches || !ctx.generation_matches {
        return PolicyOutcome::new(
            ActionPhase::CleanupPreserve,
            Decision::StopAndDrain,
            State::Interrupted,
            vec![ReasonCode::GenerationMismatch],
            CleanupAction::PreserveOnTargetMismatch,
        );
    }

    let has_unrecorded = ctx
        .observed_files
        .iter()
        .any(|f| !ctx.recorded_owned_files.contains(f));
    if has_unrecorded {
        return PolicyOutcome::new(
            ActionPhase::CleanupPreserve,
            Decision::StopAndDrain,
            State::Interrupted,
            vec![ReasonCode::InterruptedCleanupAmbiguousLeftovers],
            CleanupAction::PreserveAmbiguousFiles,
        );
    }

    PolicyOutcome::new(
        ActionPhase::Allow,
        Decision::Allow,
        State::Completed,
        Vec::new(),
        CleanupAction::DeleteRecordedOwnedOnly,
    )
}

//! Offline safety policy simulator for FS-005.
//! Pure evaluation over synthetic inventory and runtime events; no device access or real I/O.

mod rules;
mod types;

pub use rules::{
    evaluate_cleanup, evaluate_preflight, evaluate_runtime_event, required_reserve_bytes,
    sanitize_display_label,
};
pub use types::{
    ActionPhase, ActiveJob, CleanupAction, CleanupContext, ConsentRecord, Decision,
    InventorySnapshot, MappingKind, MappingRecord, MediumRecord, PartitionRecord, PartitionRole,
    Platform, PolicyOperation, PolicyOutcome, PolicyRequest, ReasonCode, RuntimeEvent, SafetyClass,
    TargetSelector, VolumeRecord,
};
pub use types::{MAX_CONSENT_AGE_SECONDS, MIN_RESERVE_BYTES};

#[cfg(test)]
mod tests;

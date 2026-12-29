//! Typed policy inputs, decisions, and denial reasons for FS-005.
//! Pure data structures using only `std`; no OS handles or hardware access.

use crate::summary::State;

/// 256 MiB minimum reserve required by `docs/methods.md` (V01 step 1).
pub const MIN_RESERVE_BYTES: u64 = 256 * 1024 * 1024;

/// Exclusive age limit in monotonic seconds for ephemeral S2 consent (`docs/safety.md` step 4).
pub const MAX_CONSENT_AGE_SECONDS: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SafetyClass {
    S0,
    S1,
    S2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolicyOperation {
    Inspect,
    Verify,
    Benchmark,
    RetentionCheck,
    CleanupRecovery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionPhase {
    PreFlightRefusal,
    ActiveStop,
    CleanupPreserve,
    Allow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Refuse,
    StopAndDrain,
    Allow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupAction {
    None,
    DeleteRecordedOwnedOnly,
    PreserveAmbiguousFiles,
    PreserveOnTargetMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReasonCode {
    TargetReplacedDuringOperation,
    GenerationMismatch,
    AmbiguousDeviceIdentity,
    DuplicateSerialNumber,
    MissingExplicitConsent,
    UnverifiableBackingIdentity,
    MissingDeviceIdentifiers,
    InternalSystemDiskProtected,
    ExternalBootDiskProtected,
    TargetContainsUserData,
    ProtectedSiblingPartition,
    MultipleVolumesOnMedium,
    UnknownStorageTopology,
    UnresolvedPhysicalParent,
    SharedAllocationPool,
    MultiExtentVolumeUnsupported,
    MultipleBackingMedia,
    BindMountRejected,
    MountCrossingOrAlias,
    EncryptedMappingInspectionOnly,
    ConsentExpired,
    UnexpectedDeviceLoss,
    OperatorCancelled,
    DataMismatchDetected,
    InterruptedCleanupAmbiguousLeftovers,
    RestartInvalidatedConsent,
    InsufficientFreeSpaceAfterReserve,
    ConcurrentJobLeaseActive,
    MalformedDeviceMetadata,
    InvalidReportedCapacity,
    DeviceEventsLost,
    TopologyRescanRequired,
    UnsupportedFilesystem,
    SymlinkOrReparseRejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartitionRole {
    Data,
    EfiSystem,
    RootOs,
    Recovery,
    Swap,
    ApfsContainer,
    LuksContainer,
    DatabaseOrLog,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingKind {
    Direct,
    ApfsSharedContainer,
    WindowsMultiExtent,
    BindMount,
    DmCrypt,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetSelector<'a> {
    VolumeId(&'a str),
    Serial(&'a str),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediumRecord {
    pub id: String,
    pub session_id: String,
    pub generation: u64,
    pub serial: Option<String>,
    pub wwn: Option<String>,
    pub eui64: Option<String>,
    pub model: Option<String>,
    pub reported_bytes: Option<u64>,
    pub reported_bytes_malformed: bool,
    pub is_external: bool,
    pub is_boot: bool,
    pub is_system: bool,
    pub bridge_identity_trustworthy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionRecord {
    pub id: String,
    pub medium_id: String,
    pub role: PartitionRole,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappingRecord {
    pub id: String,
    pub kind: MappingKind,
    pub backing_media_ids: Vec<String>,
    pub backing_resolved: bool,
    pub shared_allocation_pool: bool,
    pub extent_count: u32,
    pub is_bind_mount: bool,
    pub is_encrypted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeRecord {
    pub id: String,
    pub medium_ids: Vec<String>,
    pub mapping_id: Option<String>,
    pub filesystem: String,
    pub supported_filesystem: bool,
    pub mount_path: String,
    pub has_symlink_or_reparse: bool,
    pub free_bytes: u64,
    pub has_user_data: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventorySnapshot {
    pub platform: Platform,
    pub media: Vec<MediumRecord>,
    pub partitions: Vec<PartitionRecord>,
    pub mappings: Vec<MappingRecord>,
    pub volumes: Vec<VolumeRecord>,
    pub active_leases: Vec<String>,
    pub events_lost: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentRecord {
    pub token: String,
    pub session_id: String,
    pub generation: u64,
    pub age_seconds: u64,
    pub single_use_remaining: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyRequest<'a> {
    pub safety_class: SafetyClass,
    pub operation: PolicyOperation,
    pub target: TargetSelector<'a>,
    pub planned_bytes: Option<u64>,
    pub consent: Option<&'a ConsentRecord>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveJob {
    pub job_id: String,
    pub session_id: String,
    pub generation: u64,
    pub medium_id: String,
    pub volume_id: String,
    pub owned_files: Vec<String>,
    pub mismatch_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeEvent {
    MediumReplaced {
        new_medium_id: String,
        new_session_id: String,
        new_generation: u64,
    },
    DeviceDisconnected,
    DeviceEventsLost,
    CancelRequested,
    LowSpaceDetected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupContext {
    pub target_verified: bool,
    pub session_matches: bool,
    pub generation_matches: bool,
    pub restarted_after_crash: bool,
    pub recorded_owned_files: Vec<String>,
    pub observed_files: Vec<String>,
}

/// Pure policy evaluation result.
/// `simulation_only` is always `true`; this crate never authorizes real I/O.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyOutcome {
    pub action_phase: ActionPhase,
    pub decision: Decision,
    pub terminal_state: State,
    pub reasons: Vec<ReasonCode>,
    pub cleanup_action: CleanupAction,
    simulation_only: bool,
}

impl PolicyOutcome {
    pub(crate) fn new(
        action_phase: ActionPhase,
        decision: Decision,
        terminal_state: State,
        reasons: Vec<ReasonCode>,
        cleanup_action: CleanupAction,
    ) -> Self {
        Self {
            action_phase,
            decision,
            terminal_state,
            reasons,
            cleanup_action,
            simulation_only: true,
        }
    }

    /// Always `true`: simulated policy outcomes cannot authorize physical writes.
    pub fn is_simulation_only(&self) -> bool {
        self.simulation_only
    }
}

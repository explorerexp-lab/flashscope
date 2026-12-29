//! Opt-in local history and persistence prototype (`FS-013`).
//! Implements versioned migrations, foreign-key enforcement, rollback,
//! interrupted-job recovery, comparable-run filtering, and redacted export.

pub mod migrations;
pub mod store;
pub mod types;

pub use migrations::{
    CURRENT_SCHEMA_VERSION, MIGRATION_0001_SQL, MigrationDecision, evaluate_schema_version,
};
pub use store::{HistoryError, HistoryStore};
pub use types::{
    BenchmarkContext, ChunkRecord, ComparisonResult, DeletionOutcome, EventRecord,
    IdentityConfidence, JobRecord, ManifestRecord, MediaRecord, ObservationRecord,
    RedactedReportExport, SessionRecord, state_to_wire, verdict_to_wire,
};

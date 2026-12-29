//! Typed local history records and redacted export structures (`FS-013`).

use flashscope_core::summary::{State, Verdict};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IdentityConfidence {
    Strong,
    Moderate,
    Ambiguous,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaRecord {
    pub local_id: String,
    pub user_alias: Option<String>,
    pub match_quality: IdentityConfidence,
    pub created_utc: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub id: String,
    pub media_id: Option<String>,
    pub generation: u64,
    pub platform: String,
    pub topology_digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BenchmarkContext {
    pub filesystem: String,
    pub connection_type: String,
    pub cache_policy: String,
    pub engine_version: String,
    pub profile_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub session_id: String,
    pub operation: String,
    pub method_version: String,
    pub state: String,
    pub is_running: bool,
    pub started_utc: String,
    pub finished_utc: Option<String>,
    pub verified_bytes_text: String,
    pub mismatch_bytes_text: String,
    pub verdict: Option<String>,
    pub identity_confidence: IdentityConfidence,
    pub benchmark_context: Option<BenchmarkContext>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventRecord {
    pub job_id: String,
    pub sequence: u64,
    pub elapsed_ms: u64,
    pub kind: String,
    pub safe_payload: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationRecord {
    pub id: String,
    pub job_id: String,
    pub source: String,
    pub metric: String,
    pub value_text: String,
    pub unit: String,
    pub scope: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestRecord {
    pub id: String,
    pub job_id: String,
    pub version: u32,
    pub algorithm: String,
    pub chunk_size_text: String,
    pub root_digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkRecord {
    pub manifest_id: String,
    pub ordinal: u64,
    pub length_text: String,
    pub digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparisonResult {
    pub comparable: bool,
    pub exclusion_reason: Option<String>,
}

/// Portable redacted export: never includes raw serials, paths, or credentials.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedReportExport {
    pub export_version: u32,
    pub job_id: String,
    pub operation: String,
    pub method_version: String,
    pub state: String,
    pub verified_bytes_text: String,
    pub mismatch_bytes_text: String,
    pub verdict: Option<String>,
    pub observations: Vec<ObservationRecord>,
}

/// Result of deleting a run or manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletionOutcome {
    pub deleted_job: bool,
    pub last_manifest_warning: bool,
}

pub fn state_to_wire(s: State) -> &'static str {
    s.as_str()
}

pub fn verdict_to_wire(v: Verdict) -> &'static str {
    v.as_str()
}

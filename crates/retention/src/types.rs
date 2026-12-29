//! Typed retention manifest and verification structures (`FS-014`).

use serde::{Deserialize, Serialize};

pub const CURRENT_MANIFEST_VERSION: u32 = 1;
pub const DEFAULT_CHUNK_SIZE_BYTES: u64 = 4 * 1024 * 1024;
pub const EXPECTED_DIGEST_HEX_LEN: usize = 64;

/// Hasher port for chunk and manifest integrity.
/// Production builds inject the reviewed `blake3` crate implementation.
pub trait ChunkHasher {
    fn algorithm_id(&self) -> &'static str;
    fn hash_hex(&self, data: &[u8]) -> String;
}

/// One ordered chunk entry inside a retention manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestChunk {
    pub ordinal: u64,
    pub length_bytes: u64,
    pub digest_hex: String,
}

/// One payload file entry inside a retention manifest (relative ordinal/name only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFile {
    pub relative_name: String,
    pub expected_length_bytes: u64,
    pub chunks: Vec<ManifestChunk>,
}

/// Versioned retention baseline manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetentionManifest {
    pub version: u32,
    pub run_id: String,
    pub method_id: String,
    pub algorithm: String,
    pub chunk_size_bytes: u64,
    pub created_utc_epoch_secs: u64,
    pub files: Vec<ManifestFile>,
    pub manifest_digest_hex: String,
}

/// Retention interval and clock-uncertainty metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetentionInterval {
    pub observed_elapsed_secs: Option<u64>,
    pub clock_uncertainty_secs: u64,
    pub user_reported_unpowered_secs: Option<u64>,
    pub interval_valid: bool,
}

/// Outcome of verifying payloads against a retention manifest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetentionOutcome {
    VerifiedInterval,
    CorruptedPayload,
    MissingPayload,
    TruncatedPayload,
    UnexpectedPayload,
    InsufficientBaseline,
}

/// Detailed verification summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetentionVerificationSummary {
    pub run_id: String,
    pub outcome: RetentionOutcome,
    pub interval: RetentionInterval,
    pub verified_chunks: u64,
    pub corrupted_chunks: u64,
    pub missing_chunks: u64,
    pub truncated_files: Vec<String>,
    pub unexpected_files: Vec<String>,
    pub missing_files: Vec<String>,
}

/// Portable redacted manifest export (no host paths or device identifiers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedactedManifestExport {
    pub version: u32,
    pub run_id: String,
    pub algorithm: String,
    pub chunk_size_bytes: u64,
    pub file_count: usize,
    pub total_expected_bytes: u64,
    pub manifest_digest_hex: String,
}

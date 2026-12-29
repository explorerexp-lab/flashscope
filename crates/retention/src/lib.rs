//! Offline retention manifest and verification crate (`FS-014`).
//! Uses a `ChunkHasher` port targeting the reviewed `blake3` crate without custom cryptography.

pub mod manifest;
pub mod types;
pub mod verifier;

pub use manifest::{
    ManifestError, build_manifest_from_buffers, export_redacted_manifest, validate_digest_hex,
    validate_manifest, validate_relative_name,
};
pub use types::{
    CURRENT_MANIFEST_VERSION, ChunkHasher, DEFAULT_CHUNK_SIZE_BYTES, EXPECTED_DIGEST_HEX_LEN,
    ManifestChunk, ManifestFile, RedactedManifestExport, RetentionInterval, RetentionManifest,
    RetentionOutcome, RetentionVerificationSummary,
};
pub use verifier::{compute_retention_interval, read_private_temp_dir, verify_buffers};

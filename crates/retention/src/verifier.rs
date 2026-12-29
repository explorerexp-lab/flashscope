//! Retention baseline verification over in-memory buffers and private temp directories.

use crate::manifest::{ManifestError, validate_manifest, validate_relative_name};
use crate::types::{
    ChunkHasher, RetentionInterval, RetentionManifest, RetentionOutcome,
    RetentionVerificationSummary,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Compute retention interval while distinguishing verified elapsed time from user-reported unpowered time.
pub fn compute_retention_interval(
    created_utc_epoch_secs: u64,
    checked_utc_epoch_secs: u64,
    clock_uncertainty_secs: u64,
    user_reported_unpowered_secs: Option<u64>,
) -> RetentionInterval {
    if checked_utc_epoch_secs < created_utc_epoch_secs {
        return RetentionInterval {
            observed_elapsed_secs: None,
            clock_uncertainty_secs,
            user_reported_unpowered_secs,
            interval_valid: false,
        };
    }
    RetentionInterval {
        observed_elapsed_secs: Some(checked_utc_epoch_secs - created_utc_epoch_secs),
        clock_uncertainty_secs,
        user_reported_unpowered_secs,
        interval_valid: true,
    }
}

/// Verify in-memory payload buffers against a validated retention manifest.
pub fn verify_buffers(
    manifest: &RetentionManifest,
    observed: &BTreeMap<String, Vec<u8>>,
    checked_utc_epoch_secs: u64,
    clock_uncertainty_secs: u64,
    user_reported_unpowered_secs: Option<u64>,
    hasher: &dyn ChunkHasher,
) -> Result<RetentionVerificationSummary, ManifestError> {
    let _ = validate_manifest(manifest, hasher)?;
    let interval = compute_retention_interval(
        manifest.created_utc_epoch_secs,
        checked_utc_epoch_secs,
        clock_uncertainty_secs,
        user_reported_unpowered_secs,
    );

    let chunk_usize =
        usize::try_from(manifest.chunk_size_bytes).map_err(|_| ManifestError::IntegerOverflow)?;
    let mut verified_chunks = 0u64;
    let mut corrupted_chunks = 0u64;
    let mut missing_chunks = 0u64;
    let mut truncated_files = Vec::new();
    let mut missing_files = Vec::new();
    let mut unexpected_files = Vec::new();

    for name in observed.keys() {
        if !manifest.files.iter().any(|f| &f.relative_name == name) {
            unexpected_files.push(name.clone());
        }
    }

    for f in &manifest.files {
        let Some(data) = observed.get(&f.relative_name) else {
            missing_files.push(f.relative_name.clone());
            missing_chunks = missing_chunks.saturating_add(f.chunks.len() as u64);
            continue;
        };

        let obs_len = data.len() as u64;
        if obs_len < f.expected_length_bytes {
            truncated_files.push(f.relative_name.clone());
        } else if obs_len > f.expected_length_bytes {
            unexpected_files.push(f.relative_name.clone());
        }

        for chunk in &f.chunks {
            let start = usize::try_from(
                chunk
                    .ordinal
                    .checked_mul(manifest.chunk_size_bytes)
                    .ok_or(ManifestError::IntegerOverflow)?,
            )
            .map_err(|_| ManifestError::IntegerOverflow)?;
            let expected_len =
                usize::try_from(chunk.length_bytes).map_err(|_| ManifestError::IntegerOverflow)?;

            if start >= data.len() {
                missing_chunks = missing_chunks.saturating_add(1);
                continue;
            }
            let end = start.saturating_add(expected_len).min(data.len());
            let slice = &data[start..end];
            if slice.len() < expected_len.min(chunk_usize) {
                missing_chunks = missing_chunks.saturating_add(1);
                continue;
            }
            let actual = hasher.hash_hex(slice);
            if actual == chunk.digest_hex {
                verified_chunks = verified_chunks.saturating_add(1);
            } else {
                corrupted_chunks = corrupted_chunks.saturating_add(1);
            }
        }
    }

    let outcome = if corrupted_chunks > 0 {
        RetentionOutcome::CorruptedPayload
    } else if !truncated_files.is_empty() {
        RetentionOutcome::TruncatedPayload
    } else if !missing_files.is_empty() || missing_chunks > 0 {
        RetentionOutcome::MissingPayload
    } else if !unexpected_files.is_empty() {
        RetentionOutcome::UnexpectedPayload
    } else if !interval.interval_valid {
        RetentionOutcome::InsufficientBaseline
    } else {
        RetentionOutcome::VerifiedInterval
    };

    Ok(RetentionVerificationSummary {
        run_id: manifest.run_id.clone(),
        outcome,
        interval,
        verified_chunks,
        corrupted_chunks,
        missing_chunks,
        truncated_files,
        unexpected_files,
        missing_files,
    })
}

/// Safely read a private temporary directory into memory, rejecting symlinks and traversal names.
pub fn read_private_temp_dir(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>, ManifestError> {
    let mut map = BTreeMap::new();
    let entries = fs::read_dir(dir).map_err(|_| ManifestError::MissingBaselineInfo("temp_dir"))?;
    for entry in entries {
        let entry = entry.map_err(|_| ManifestError::MissingBaselineInfo("temp_dir_entry"))?;
        let meta = fs::symlink_metadata(entry.path())
            .map_err(|_| ManifestError::MissingBaselineInfo("metadata"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if meta.file_type().is_symlink() {
            return Err(ManifestError::SymlinkRejected(name));
        }
        validate_relative_name(&name)?;
        if meta.is_file() {
            let bytes =
                fs::read(entry.path()).map_err(|_| ManifestError::MissingBaselineInfo("read"))?;
            map.insert(name, bytes);
        }
    }
    Ok(map)
}

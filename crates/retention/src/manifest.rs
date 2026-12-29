//! Retention manifest builder, validation, and redacted export.

use crate::types::{
    CURRENT_MANIFEST_VERSION, ChunkHasher, EXPECTED_DIGEST_HEX_LEN, ManifestChunk, ManifestFile,
    RedactedManifestExport, RetentionManifest,
};

/// Errors returned on unsafe, malformed, or unsupported retention manifests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestError {
    UnsupportedVersion(u32),
    MissingBaselineInfo(&'static str),
    InvalidChunkSize,
    InvalidRelativePath(String),
    SymlinkRejected(String),
    InvalidDigestLength(String),
    InvalidChunkOrder {
        file: String,
        expected: u64,
        got: u64,
    },
    InvalidChunkCount {
        file: String,
    },
    IntegerOverflow,
    ManifestDigestMismatch,
}

/// Validate a relative payload filename: rejects empty, absolute, traversal (`..`), and separators.
pub fn validate_relative_name(name: &str) -> Result<(), ManifestError> {
    if name.is_empty()
        || name.starts_with('/')
        || name.starts_with('\\')
        || name.contains("..")
        || name.contains('/')
        || name.contains('\\')
        || name.contains(':')
        || name.bytes().any(|b| b == 0)
    {
        return Err(ManifestError::InvalidRelativePath(name.to_string()));
    }
    Ok(())
}

pub fn validate_digest_hex(hex: &str) -> Result<(), ManifestError> {
    if hex.len() != EXPECTED_DIGEST_HEX_LEN || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ManifestError::InvalidDigestLength(hex.to_string()));
    }
    Ok(())
}

fn encode_manifest_body(m: &RetentionManifest) -> Vec<u8> {
    let mut out = format!(
        "v={};run={};method={};alg={};cs={};ts={};",
        m.version, m.run_id, m.method_id, m.algorithm, m.chunk_size_bytes, m.created_utc_epoch_secs
    );
    for f in &m.files {
        out.push_str(&format!(
            "F:{}:{}:",
            f.relative_name, f.expected_length_bytes
        ));
        for c in &f.chunks {
            out.push_str(&format!(
                "{}:{}:{};",
                c.ordinal, c.length_bytes, c.digest_hex
            ));
        }
    }
    out.into_bytes()
}

/// Build a signed/hashed retention manifest from in-memory synthetic payload buffers.
pub fn build_manifest_from_buffers(
    run_id: &str,
    method_id: &str,
    chunk_size_bytes: u64,
    created_utc_epoch_secs: u64,
    inputs: &[(&str, &[u8])],
    hasher: &dyn ChunkHasher,
) -> Result<RetentionManifest, ManifestError> {
    if run_id.trim().is_empty() {
        return Err(ManifestError::MissingBaselineInfo("run_id"));
    }
    if method_id.trim().is_empty() {
        return Err(ManifestError::MissingBaselineInfo("method_id"));
    }
    if chunk_size_bytes == 0 {
        return Err(ManifestError::InvalidChunkSize);
    }
    if inputs.is_empty() {
        return Err(ManifestError::MissingBaselineInfo("files"));
    }

    let chunk_usize =
        usize::try_from(chunk_size_bytes).map_err(|_| ManifestError::IntegerOverflow)?;
    let mut files = Vec::with_capacity(inputs.len());

    for &(name, data) in inputs {
        validate_relative_name(name)?;
        let mut chunks = Vec::new();
        for (idx, slice) in data.chunks(chunk_usize).enumerate() {
            let digest_hex = hasher.hash_hex(slice);
            validate_digest_hex(&digest_hex)?;
            chunks.push(ManifestChunk {
                ordinal: idx as u64,
                length_bytes: slice.len() as u64,
                digest_hex,
            });
        }
        files.push(ManifestFile {
            relative_name: name.to_string(),
            expected_length_bytes: data.len() as u64,
            chunks,
        });
    }

    let mut manifest = RetentionManifest {
        version: CURRENT_MANIFEST_VERSION,
        run_id: run_id.to_string(),
        method_id: method_id.to_string(),
        algorithm: hasher.algorithm_id().to_string(),
        chunk_size_bytes,
        created_utc_epoch_secs,
        files,
        manifest_digest_hex: String::new(),
    };
    let digest = hasher.hash_hex(&encode_manifest_body(&manifest));
    validate_digest_hex(&digest)?;
    manifest.manifest_digest_hex = digest;
    Ok(manifest)
}

/// Validate manifest structure, version, ordering, lengths, and manifest digest.
pub fn validate_manifest(
    manifest: &RetentionManifest,
    hasher: &dyn ChunkHasher,
) -> Result<u64, ManifestError> {
    if manifest.version != CURRENT_MANIFEST_VERSION {
        return Err(ManifestError::UnsupportedVersion(manifest.version));
    }
    if manifest.run_id.trim().is_empty() {
        return Err(ManifestError::MissingBaselineInfo("run_id"));
    }
    if manifest.chunk_size_bytes == 0 {
        return Err(ManifestError::InvalidChunkSize);
    }
    if manifest.files.is_empty() {
        return Err(ManifestError::MissingBaselineInfo("files"));
    }
    validate_digest_hex(&manifest.manifest_digest_hex)?;

    let mut total_bytes = 0u64;
    for f in &manifest.files {
        validate_relative_name(&f.relative_name)?;
        let expected_chunks = if f.expected_length_bytes == 0 {
            0
        } else {
            f.expected_length_bytes.div_ceil(manifest.chunk_size_bytes)
        };
        if (f.chunks.len() as u64) != expected_chunks {
            return Err(ManifestError::InvalidChunkCount {
                file: f.relative_name.clone(),
            });
        }
        let mut file_sum = 0u64;
        for (idx, c) in f.chunks.iter().enumerate() {
            if c.ordinal != idx as u64 {
                return Err(ManifestError::InvalidChunkOrder {
                    file: f.relative_name.clone(),
                    expected: idx as u64,
                    got: c.ordinal,
                });
            }
            validate_digest_hex(&c.digest_hex)?;
            file_sum = file_sum
                .checked_add(c.length_bytes)
                .ok_or(ManifestError::IntegerOverflow)?;
        }
        if file_sum != f.expected_length_bytes {
            return Err(ManifestError::InvalidChunkCount {
                file: f.relative_name.clone(),
            });
        }
        total_bytes = total_bytes
            .checked_add(f.expected_length_bytes)
            .ok_or(ManifestError::IntegerOverflow)?;
    }

    let recomputed = hasher.hash_hex(&encode_manifest_body(manifest));
    if recomputed != manifest.manifest_digest_hex {
        return Err(ManifestError::ManifestDigestMismatch);
    }
    Ok(total_bytes)
}

/// Export a portable redacted summary of a validated manifest.
pub fn export_redacted_manifest(
    manifest: &RetentionManifest,
    total_expected_bytes: u64,
) -> RedactedManifestExport {
    RedactedManifestExport {
        version: manifest.version,
        run_id: manifest.run_id.clone(),
        algorithm: manifest.algorithm.clone(),
        chunk_size_bytes: manifest.chunk_size_bytes,
        file_count: manifest.files.len(),
        total_expected_bytes,
        manifest_digest_hex: manifest.manifest_digest_hex.clone(),
    }
}

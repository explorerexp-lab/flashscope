//! Deterministic offline tests for `flashscope-retention` (`FS-014`).
//! Uses a deterministic test hasher double (never custom crypto) and private temp dirs.

use flashscope_retention::{
    CURRENT_MANIFEST_VERSION, ChunkHasher, ManifestError, RetentionOutcome,
    build_manifest_from_buffers, compute_retention_interval, export_redacted_manifest,
    read_private_temp_dir, validate_manifest, validate_relative_name, verify_buffers,
};
use std::collections::BTreeMap;

/// Deterministic 64-hex test hasher double (not a cryptographic hash; production uses `blake3`).
struct TestHasher;

impl ChunkHasher for TestHasher {
    fn algorithm_id(&self) -> &'static str {
        "test-blake3-double"
    }

    fn hash_hex(&self, data: &[u8]) -> String {
        let mut s = [0u64; 4];
        for (i, &b) in data.iter().enumerate() {
            let lane = i % 4;
            s[lane] = s[lane]
                .wrapping_mul(1315423911)
                .wrapping_add(u64::from(b) + 1);
        }
        format!("{:016x}{:016x}{:016x}{:016x}", s[0], s[1], s[2], s[3])
    }
}

fn sample_payload() -> (Vec<u8>, Vec<u8>) {
    let a = vec![b'A'; 10];
    let b = vec![b'B'; 6];
    (a, b)
}

#[test]
fn t01_build_and_verify_happy_path() {
    let (a, b) = sample_payload();
    let m = build_manifest_from_buffers(
        "run-1",
        "T01-1.0",
        4,
        1_000_000,
        &[("0001.bin", &a), ("0002.bin", &b)],
        &TestHasher,
    )
    .unwrap();
    let mut obs = BTreeMap::new();
    obs.insert("0001.bin".to_string(), a);
    obs.insert("0002.bin".to_string(), b);
    let summary = verify_buffers(&m, &obs, 1_604_800, 5, Some(600_000), &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::VerifiedInterval);
    assert_eq!(summary.verified_chunks, 5);
    assert_eq!(summary.interval.observed_elapsed_secs, Some(604_800));
    assert_eq!(summary.interval.user_reported_unpowered_secs, Some(600_000));
}

#[test]
fn t02_corrupted_chunk_detected() {
    let (a, b) = sample_payload();
    let m = build_manifest_from_buffers(
        "run-1",
        "T01-1.0",
        4,
        100,
        &[("0001.bin", &a), ("0002.bin", &b)],
        &TestHasher,
    )
    .unwrap();
    let mut obs = BTreeMap::new();
    let mut bad_a = a;
    bad_a[5] ^= 0xFF;
    obs.insert("0001.bin".to_string(), bad_a);
    obs.insert("0002.bin".to_string(), b);
    let summary = verify_buffers(&m, &obs, 200, 0, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::CorruptedPayload);
    assert_eq!(summary.corrupted_chunks, 1);
}

#[test]
fn t03_missing_file_detected() {
    let (a, b) = sample_payload();
    let m = build_manifest_from_buffers(
        "run-1",
        "T01-1.0",
        4,
        100,
        &[("0001.bin", &a), ("0002.bin", &b)],
        &TestHasher,
    )
    .unwrap();
    let mut obs = BTreeMap::new();
    obs.insert("0001.bin".to_string(), a);
    let summary = verify_buffers(&m, &obs, 200, 0, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::MissingPayload);
    assert_eq!(summary.missing_files, vec!["0002.bin"]);
    assert_eq!(summary.missing_chunks, 2);
}

#[test]
fn t04_truncated_payload_detected() {
    let (a, _) = sample_payload();
    let m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    let mut obs = BTreeMap::new();
    obs.insert("0001.bin".to_string(), a[..5].to_vec());
    let summary = verify_buffers(&m, &obs, 200, 0, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::TruncatedPayload);
    assert_eq!(summary.truncated_files, vec!["0001.bin"]);
}

#[test]
fn t05_unexpected_extra_file_detected() {
    let (a, _) = sample_payload();
    let m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    let mut obs = BTreeMap::new();
    obs.insert("0001.bin".to_string(), a);
    obs.insert("extra.bin".to_string(), vec![1, 2, 3]);
    let summary = verify_buffers(&m, &obs, 200, 0, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::UnexpectedPayload);
    assert_eq!(summary.unexpected_files, vec!["extra.bin"]);
}

#[test]
fn t06_unexpected_trailing_bytes_detected() {
    let (a, _) = sample_payload();
    let m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    let mut obs = BTreeMap::new();
    let mut extended = a;
    extended.push(0x99);
    obs.insert("0001.bin".to_string(), extended);
    let summary = verify_buffers(&m, &obs, 200, 0, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::UnexpectedPayload);
}

#[test]
fn t07_rejects_absolute_and_traversal_paths() {
    for bad in [
        "/etc/passwd",
        "\\Windows\\win.ini",
        "../secret",
        "a/b",
        "C:file",
        "",
    ] {
        assert!(matches!(
            validate_relative_name(bad),
            Err(ManifestError::InvalidRelativePath(_))
        ));
    }
}

#[test]
fn t08_rejects_unsupported_manifest_version() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.version = CURRENT_MANIFEST_VERSION + 1;
    assert_eq!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::UnsupportedVersion(
            CURRENT_MANIFEST_VERSION + 1
        ))
    );
}

#[test]
fn t09_rejects_tampered_manifest_digest() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.manifest_digest_hex = "0".repeat(64);
    assert_eq!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::ManifestDigestMismatch)
    );
}

#[test]
fn t10_rejects_malformed_digest_length() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.files[0].chunks[0].digest_hex = "abcd".to_string();
    assert!(matches!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::InvalidDigestLength(_))
    ));
}

#[test]
fn t11_rejects_invalid_chunk_order() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.files[0].chunks[1].ordinal = 9;
    assert!(matches!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::InvalidChunkOrder { .. })
    ));
}

#[test]
fn t12_rejects_invalid_chunk_count() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.files[0].chunks.pop();
    assert!(matches!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::InvalidChunkCount { .. })
    ));
}

#[test]
fn t13_rejects_integer_overflow_in_chunk_lengths() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.files[0].chunks[0].length_bytes = u64::MAX;
    assert_eq!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::IntegerOverflow)
    );
}

#[test]
fn t14_rejects_missing_baseline_info() {
    let (a, _) = sample_payload();
    assert_eq!(
        build_manifest_from_buffers("  ", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher),
        Err(ManifestError::MissingBaselineInfo("run_id"))
    );
    assert_eq!(
        build_manifest_from_buffers("run-1", "  ", 4, 100, &[("0001.bin", &a)], &TestHasher),
        Err(ManifestError::MissingBaselineInfo("method_id"))
    );
    assert_eq!(
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[], &TestHasher),
        Err(ManifestError::MissingBaselineInfo("files"))
    );
}

#[test]
fn t15_rejects_zero_chunk_size() {
    let (a, _) = sample_payload();
    assert_eq!(
        build_manifest_from_buffers("run-1", "T01-1.0", 0, 100, &[("0001.bin", &a)], &TestHasher),
        Err(ManifestError::InvalidChunkSize)
    );
}

#[test]
fn t16_clock_rollback_marks_interval_invalid() {
    let interval = compute_retention_interval(1000, 900, 2, Some(500));
    assert!(!interval.interval_valid);
    assert_eq!(interval.observed_elapsed_secs, None);
    assert_eq!(interval.user_reported_unpowered_secs, Some(500));
}

#[test]
fn t17_clock_rollback_yields_insufficient_baseline_even_if_bytes_match() {
    let (a, _) = sample_payload();
    let m = build_manifest_from_buffers(
        "run-1",
        "T01-1.0",
        4,
        1000,
        &[("0001.bin", &a)],
        &TestHasher,
    )
    .unwrap();
    let mut obs = BTreeMap::new();
    obs.insert("0001.bin".to_string(), a);
    let summary = verify_buffers(&m, &obs, 900, 10, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::InsufficientBaseline);
}

#[test]
fn t18_redacted_manifest_export_omits_paths() {
    let (a, b) = sample_payload();
    let m = build_manifest_from_buffers(
        "run-1",
        "T01-1.0",
        4,
        100,
        &[("0001.bin", &a), ("0002.bin", &b)],
        &TestHasher,
    )
    .unwrap();
    let total = validate_manifest(&m, &TestHasher).unwrap();
    let redacted = export_redacted_manifest(&m, total);
    assert_eq!(redacted.file_count, 2);
    assert_eq!(redacted.total_expected_bytes, 16);
    assert_eq!(redacted.run_id, "run-1");
}

#[test]
fn t19_private_temp_dir_verification_and_cleanup() {
    let dir = std::env::temp_dir().join("flashscope_ret_test_19");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let data = vec![b'Z'; 12];
    std::fs::write(dir.join("0001.bin"), &data).unwrap();
    let m = build_manifest_from_buffers(
        "run-19",
        "T01-1.0",
        4,
        100,
        &[("0001.bin", &data)],
        &TestHasher,
    )
    .unwrap();
    let obs = read_private_temp_dir(&dir).unwrap();
    let summary = verify_buffers(&m, &obs, 200, 0, None, &TestHasher).unwrap();
    assert_eq!(summary.outcome, RetentionOutcome::VerifiedInterval);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn t20_symlink_in_temp_dir_rejected() {
    let dir = std::env::temp_dir().join("flashscope_ret_test_20");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("real.bin");
    std::fs::write(&target, b"hello").unwrap();
    std::os::unix::fs::symlink(&target, dir.join("link.bin")).unwrap();
    assert!(matches!(
        read_private_temp_dir(&dir),
        Err(ManifestError::SymlinkRejected(_))
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn t21_non_hex_digest_rejected() {
    let (a, _) = sample_payload();
    let mut m =
        build_manifest_from_buffers("run-1", "T01-1.0", 4, 100, &[("0001.bin", &a)], &TestHasher)
            .unwrap();
    m.files[0].chunks[0].digest_hex = "z".repeat(64);
    assert!(matches!(
        validate_manifest(&m, &TestHasher),
        Err(ManifestError::InvalidDigestLength(_))
    ));
}

#[test]
fn t22_zero_length_file_manifest_validates() {
    let m = build_manifest_from_buffers(
        "run-empty",
        "T01-1.0",
        4,
        100,
        &[("empty.bin", &[])],
        &TestHasher,
    )
    .unwrap();
    assert_eq!(validate_manifest(&m, &TestHasher), Ok(0));
}

#[test]
fn t23_configurable_chunk_size_changes_chunk_count() {
    let data = vec![1u8; 16];
    let m4 =
        build_manifest_from_buffers("r1", "T01", 4, 100, &[("f.bin", &data)], &TestHasher).unwrap();
    let m8 =
        build_manifest_from_buffers("r2", "T01", 8, 100, &[("f.bin", &data)], &TestHasher).unwrap();
    assert_eq!(m4.files[0].chunks.len(), 4);
    assert_eq!(m8.files[0].chunks.len(), 2);
}

#[test]
fn t24_zero_elapsed_interval_is_valid_baseline_check() {
    let interval = compute_retention_interval(500, 500, 0, None);
    assert!(interval.interval_valid);
    assert_eq!(interval.observed_elapsed_secs, Some(0));
}

#[test]
fn t25_null_byte_in_filename_rejected() {
    assert!(matches!(
        validate_relative_name("bad\0name.bin"),
        Err(ManifestError::InvalidRelativePath(_))
    ));
}

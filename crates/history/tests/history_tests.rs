//! Deterministic offline tests for `flashscope-history` (`FS-013`).

use flashscope_history::{
    BenchmarkContext, CURRENT_SCHEMA_VERSION, ChunkRecord, EventRecord, HistoryError, HistoryStore,
    IdentityConfidence, JobRecord, MIGRATION_0001_SQL, ManifestRecord, MediaRecord,
    MigrationDecision, ObservationRecord, SessionRecord, evaluate_schema_version,
};

fn sample_media(id: &str) -> MediaRecord {
    MediaRecord {
        local_id: id.to_string(),
        user_alias: Some("SynthUSB".to_string()),
        match_quality: IdentityConfidence::Strong,
        created_utc: "2026-12-29T00:00:00Z".to_string(),
    }
}

fn sample_session(id: &str, media_id: Option<&str>) -> SessionRecord {
    SessionRecord {
        id: id.to_string(),
        media_id: media_id.map(str::to_string),
        generation: 1,
        platform: "linux".to_string(),
        topology_digest: "sha256:synth".to_string(),
    }
}

fn sample_job(id: &str, session_id: &str) -> JobRecord {
    JobRecord {
        id: id.to_string(),
        session_id: session_id.to_string(),
        operation: "verify".to_string(),
        method_version: "V01-1.0".to_string(),
        state: "completed".to_string(),
        is_running: false,
        started_utc: "2026-12-29T00:00:01Z".to_string(),
        finished_utc: Some("2026-12-29T00:01:00Z".to_string()),
        verified_bytes_text: "1073741824".to_string(),
        mismatch_bytes_text: "0".to_string(),
        verdict: Some("passed_scope".to_string()),
        identity_confidence: IdentityConfidence::Strong,
        benchmark_context: None,
    }
}

#[test]
fn t01_migration_sql_contains_foreign_keys_and_all_tables() {
    assert!(MIGRATION_0001_SQL.contains("PRAGMA foreign_keys = ON"));
    for tbl in [
        "media",
        "sessions",
        "jobs",
        "events",
        "observations",
        "manifests",
        "chunks",
        "comparisons",
    ] {
        assert!(MIGRATION_0001_SQL.contains(tbl));
    }
}

#[test]
fn t02_schema_version_evaluation_no_downgrade_or_recreate() {
    assert_eq!(
        evaluate_schema_version(None, true),
        MigrationDecision::MigrateFrom(0)
    );
    assert_eq!(
        evaluate_schema_version(Some(CURRENT_SCHEMA_VERSION), true),
        MigrationDecision::UpToDate
    );
    assert_eq!(
        evaluate_schema_version(Some(99), true),
        MigrationDecision::OpenReadOnlyFutureSchema(99)
    );
    assert_eq!(
        evaluate_schema_version(Some(1), false),
        MigrationDecision::RefuseCorruptDatabase
    );
}

#[test]
fn t03_corrupted_database_refused_never_recreated() {
    assert_eq!(
        HistoryStore::open(Some(1), false, true).unwrap_err(),
        HistoryError::CorruptedDatabasePreserved
    );
}

#[test]
fn t04_future_schema_opens_read_only() {
    let mut store = HistoryStore::open(Some(99), true, true).unwrap();
    assert!(store.is_read_only());
    assert_eq!(
        store.insert_media(sample_media("m1")).unwrap_err(),
        HistoryError::ReadOnlyFutureSchema(99)
    );
}

#[test]
fn t05_opt_in_required_before_recording() {
    let mut store = HistoryStore::open(None, true, false).unwrap();
    assert_eq!(
        store.insert_media(sample_media("m1")).unwrap_err(),
        HistoryError::OptInRequired
    );
}

#[test]
fn t06_migration_failure_preserves_existing_data() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_media(sample_media("m1")).unwrap();
    assert_eq!(
        store.attempt_migration(true).unwrap_err(),
        HistoryError::SimulatedMigrationFailure
    );
    assert_eq!(store.media_count(), 1);
}

#[test]
fn t07_foreign_key_enforcement_on_session_job_event_observation_chunk() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    assert_eq!(
        store
            .insert_session(sample_session("s1", Some("missing")))
            .unwrap_err(),
        HistoryError::ForeignKeyViolation("sessions.media_id")
    );
    assert_eq!(
        store.insert_job(sample_job("j1", "missing")).unwrap_err(),
        HistoryError::ForeignKeyViolation("jobs.session_id")
    );
    assert_eq!(
        store
            .insert_event(EventRecord {
                job_id: "missing".to_string(),
                sequence: 1,
                elapsed_ms: 0,
                kind: "start".to_string(),
                safe_payload: "{}".to_string(),
            })
            .unwrap_err(),
        HistoryError::ForeignKeyViolation("events.job_id")
    );
    assert_eq!(
        store
            .insert_observation(ObservationRecord {
                id: "o1".to_string(),
                job_id: "missing".to_string(),
                source: "fixture".to_string(),
                metric: "temp".to_string(),
                value_text: "35".to_string(),
                unit: "C".to_string(),
                scope: "drive".to_string(),
            })
            .unwrap_err(),
        HistoryError::ForeignKeyViolation("observations.job_id")
    );
    assert_eq!(
        store
            .insert_chunk(ChunkRecord {
                manifest_id: "missing".to_string(),
                ordinal: 0,
                length_text: "4096".to_string(),
                digest: "abc".to_string(),
            })
            .unwrap_err(),
        HistoryError::ForeignKeyViolation("chunks.manifest_id")
    );
}

#[test]
fn t08_transaction_rollback_reverts_all_changes() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    let res: Result<(), HistoryError> = store.transaction(|s| {
        s.insert_media(sample_media("m1"))?;
        s.insert_session(sample_session("s1", Some("m1")))?;
        Err(HistoryError::SimulatedMigrationFailure)
    });
    assert!(res.is_err());
    assert_eq!(store.media_count(), 0);
    assert!(store.session("s1").is_none());
}

#[test]
fn t09_transaction_commit_persists_atomically() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store
        .transaction(|s| {
            s.insert_media(sample_media("m1"))?;
            s.insert_session(sample_session("s1", Some("m1")))?;
            s.insert_job(sample_job("j1", "s1"))
        })
        .unwrap();
    assert_eq!(store.job_count(), 1);
}

#[test]
fn t10_interrupted_job_recovery_marks_interrupted_without_resuming() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    let mut job = sample_job("j1", "s1");
    job.is_running = true;
    job.state = "running".to_string();
    job.finished_utc = None;
    job.verdict = None;
    store.insert_job(job).unwrap();

    let recovered = store.recover_interrupted_jobs();
    assert_eq!(recovered, vec!["j1".to_string()]);
    assert_eq!(store.job("j1").unwrap().state, "interrupted");
    assert!(!store.job("j1").unwrap().is_running);
}

#[test]
fn t11_u64_max_byte_counts_preserved_without_precision_loss() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    let mut job = sample_job("j1", "s1");
    job.verified_bytes_text = u64::MAX.to_string();
    store.insert_job(job).unwrap();
    assert_eq!(
        store.job("j1").unwrap().verified_bytes_text,
        "18446744073709551615"
    );
}

#[test]
fn t12_invalid_byte_count_rejected() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    let mut job = sample_job("j1", "s1");
    job.verified_bytes_text = "01".to_string();
    assert!(matches!(
        store.insert_job(job),
        Err(HistoryError::InvalidByteCount(_))
    ));
}

#[test]
fn t13_ambiguous_identity_merge_blocked() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_media(sample_media("m1")).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    assert_eq!(
        store
            .link_session_to_media("s1", "m1", IdentityConfidence::Ambiguous)
            .unwrap_err(),
        HistoryError::AmbiguousIdentityMergeBlocked
    );
    assert_eq!(
        store
            .link_session_to_media("s1", "m1", IdentityConfidence::Moderate)
            .unwrap_err(),
        HistoryError::AmbiguousIdentityMergeBlocked
    );
    store
        .link_session_to_media("s1", "m1", IdentityConfidence::Strong)
        .unwrap();
    assert_eq!(store.session("s1").unwrap().media_id.as_deref(), Some("m1"));
}

#[test]
fn t14_unlink_session_clears_media_link() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_media(sample_media("m1")).unwrap();
    store
        .insert_session(sample_session("s1", Some("m1")))
        .unwrap();
    store.unlink_session("s1").unwrap();
    assert_eq!(store.session("s1").unwrap().media_id, None);
}

#[test]
fn t15_compare_runs_excludes_ambiguous_identity() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    let mut j2 = sample_job("j2", "s1");
    j2.identity_confidence = IdentityConfidence::Ambiguous;
    store.insert_job(j2).unwrap();
    let cmp = store.compare_runs("j1", "j2").unwrap();
    assert!(!cmp.comparable);
    assert_eq!(
        cmp.exclusion_reason.as_deref(),
        Some("ambiguous_device_identity")
    );
}

#[test]
fn t16_compare_runs_excludes_method_version_mismatch() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    let mut j2 = sample_job("j2", "s1");
    j2.method_version = "V01-2.0".to_string();
    store.insert_job(j2).unwrap();
    assert_eq!(
        store
            .compare_runs("j1", "j2")
            .unwrap()
            .exclusion_reason
            .as_deref(),
        Some("method_version_mismatch")
    );
}

#[test]
fn t17_compare_runs_excludes_cache_policy_and_fs_and_bus_and_engine() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    let ctx = BenchmarkContext {
        filesystem: "exfat".to_string(),
        connection_type: "USB3".to_string(),
        cache_policy: "DirectIo".to_string(),
        engine_version: "fio-3.36".to_string(),
        profile_id: "SustainedSequential".to_string(),
    };
    let mut j1 = sample_job("j1", "s1");
    j1.benchmark_context = Some(ctx.clone());
    store.insert_job(j1).unwrap();

    let mut j2 = sample_job("j2", "s1");
    let mut ctx2 = ctx.clone();
    ctx2.cache_policy = "Buffered".to_string();
    j2.benchmark_context = Some(ctx2);
    store.insert_job(j2).unwrap();
    assert_eq!(
        store
            .compare_runs("j1", "j2")
            .unwrap()
            .exclusion_reason
            .as_deref(),
        Some("cache_policy_mismatch")
    );

    let mut j3 = sample_job("j3", "s1");
    let mut ctx3 = ctx.clone();
    ctx3.filesystem = "ext4".to_string();
    j3.benchmark_context = Some(ctx3);
    store.insert_job(j3).unwrap();
    assert_eq!(
        store
            .compare_runs("j1", "j3")
            .unwrap()
            .exclusion_reason
            .as_deref(),
        Some("filesystem_mismatch")
    );
}

#[test]
fn t18_compare_runs_compatible_passes() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    let ctx = BenchmarkContext {
        filesystem: "exfat".to_string(),
        connection_type: "USB3".to_string(),
        cache_policy: "DirectIo".to_string(),
        engine_version: "fio-3.36".to_string(),
        profile_id: "QuickRead".to_string(),
    };
    let mut j1 = sample_job("j1", "s1");
    j1.benchmark_context = Some(ctx.clone());
    let mut j2 = sample_job("j2", "s1");
    j2.benchmark_context = Some(ctx);
    store.insert_job(j1).unwrap();
    store.insert_job(j2).unwrap();
    let cmp = store.compare_runs("j1", "j2").unwrap();
    assert!(cmp.comparable);
    assert_eq!(cmp.exclusion_reason, None);
}

#[test]
fn t19_redacted_export_omits_serials_paths_and_credentials() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    let export = store.export_redacted_report("j1").unwrap();
    let json = serde_json::to_string(&export).unwrap();
    assert!(!json.contains("serial"));
    assert!(!json.contains("mount_path"));
    assert!(!json.contains("password"));
    assert_eq!(export.verified_bytes_text, "1073741824");
}

#[test]
fn t20_single_run_deletion_warns_on_last_manifest() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    store
        .insert_manifest(ManifestRecord {
            id: "man1".to_string(),
            job_id: "j1".to_string(),
            version: 1,
            algorithm: "blake3".to_string(),
            chunk_size_text: "4194304".to_string(),
            root_digest: "deadbeef".to_string(),
        })
        .unwrap();
    let del = store.delete_run("j1").unwrap();
    assert!(del.deleted_job);
    assert!(del.last_manifest_warning);
    assert_eq!(store.job_count(), 0);
}

#[test]
fn t21_complete_local_purge_clears_all_tables() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_media(sample_media("m1")).unwrap();
    store
        .insert_session(sample_session("s1", Some("m1")))
        .unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    store.purge_all().unwrap();
    assert_eq!(store.media_count(), 0);
    assert_eq!(store.job_count(), 0);
}

#[test]
fn t22_duplicate_primary_keys_rejected() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_media(sample_media("m1")).unwrap();
    assert_eq!(
        store.insert_media(sample_media("m1")).unwrap_err(),
        HistoryError::DuplicatePrimaryKey("media.local_id")
    );
}

#[test]
fn t23_duplicate_event_sequence_rejected() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    let ev = EventRecord {
        job_id: "j1".to_string(),
        sequence: 1,
        elapsed_ms: 10,
        kind: "progress".to_string(),
        safe_payload: "{}".to_string(),
    };
    store.insert_event(ev.clone()).unwrap();
    assert_eq!(
        store.insert_event(ev).unwrap_err(),
        HistoryError::DuplicatePrimaryKey("events.(job_id,sequence)")
    );
}

#[test]
fn t24_duplicate_chunk_ordinal_rejected() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    store
        .insert_manifest(ManifestRecord {
            id: "man1".to_string(),
            job_id: "j1".to_string(),
            version: 1,
            algorithm: "blake3".to_string(),
            chunk_size_text: "4194304".to_string(),
            root_digest: "abc".to_string(),
        })
        .unwrap();
    let ch = ChunkRecord {
        manifest_id: "man1".to_string(),
        ordinal: 0,
        length_text: "4194304".to_string(),
        digest: "def".to_string(),
    };
    store.insert_chunk(ch.clone()).unwrap();
    assert_eq!(
        store.insert_chunk(ch).unwrap_err(),
        HistoryError::DuplicatePrimaryKey("chunks.(manifest_id,ordinal)")
    );
}

#[test]
fn t25_compare_runs_excludes_connection_and_engine_and_profile_mismatch() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    let ctx = BenchmarkContext {
        filesystem: "exfat".to_string(),
        connection_type: "USB3".to_string(),
        cache_policy: "DirectIo".to_string(),
        engine_version: "fio-3.36".to_string(),
        profile_id: "QuickRead".to_string(),
    };
    let mut j1 = sample_job("j1", "s1");
    j1.benchmark_context = Some(ctx.clone());
    store.insert_job(j1).unwrap();

    let mut j2 = sample_job("j2", "s1");
    let mut c2 = ctx.clone();
    c2.connection_type = "USB2".to_string();
    j2.benchmark_context = Some(c2);
    store.insert_job(j2).unwrap();
    assert_eq!(
        store
            .compare_runs("j1", "j2")
            .unwrap()
            .exclusion_reason
            .as_deref(),
        Some("connection_type_mismatch")
    );

    let mut j3 = sample_job("j3", "s1");
    let mut c3 = ctx.clone();
    c3.engine_version = "fio-3.35".to_string();
    j3.benchmark_context = Some(c3);
    store.insert_job(j3).unwrap();
    assert_eq!(
        store
            .compare_runs("j1", "j3")
            .unwrap()
            .exclusion_reason
            .as_deref(),
        Some("engine_version_mismatch")
    );

    let mut j4 = sample_job("j4", "s1");
    let mut c4 = ctx;
    c4.profile_id = "Random4k".to_string();
    j4.benchmark_context = Some(c4);
    store.insert_job(j4).unwrap();
    assert_eq!(
        store
            .compare_runs("j1", "j4")
            .unwrap()
            .exclusion_reason
            .as_deref(),
        Some("benchmark_profile_mismatch")
    );
}

#[test]
fn t26_delete_missing_run_returns_not_found() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    assert_eq!(
        store.delete_run("missing").unwrap_err(),
        HistoryError::NotFound("job")
    );
}

#[test]
fn t27_export_missing_job_returns_not_found() {
    let store = HistoryStore::open(None, true, true).unwrap();
    assert_eq!(
        store.export_redacted_report("missing").unwrap_err(),
        HistoryError::NotFound("job")
    );
}

#[test]
fn t28_manifest_chunk_size_canonical_validated() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    assert!(matches!(
        store.insert_manifest(ManifestRecord {
            id: "m1".to_string(),
            job_id: "j1".to_string(),
            version: 1,
            algorithm: "blake3".to_string(),
            chunk_size_text: "bad".to_string(),
            root_digest: "abc".to_string(),
        }),
        Err(HistoryError::InvalidByteCount(_))
    ));
}

#[test]
fn t29_chunk_length_canonical_validated() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    store
        .insert_manifest(ManifestRecord {
            id: "man1".to_string(),
            job_id: "j1".to_string(),
            version: 1,
            algorithm: "blake3".to_string(),
            chunk_size_text: "4194304".to_string(),
            root_digest: "abc".to_string(),
        })
        .unwrap();
    assert!(matches!(
        store.insert_chunk(ChunkRecord {
            manifest_id: "man1".to_string(),
            ordinal: 0,
            length_text: "007".to_string(),
            digest: "abc".to_string(),
        }),
        Err(HistoryError::InvalidByteCount(_))
    ));
}

#[test]
fn t30_observations_included_in_redacted_export() {
    let mut store = HistoryStore::open(None, true, true).unwrap();
    store.insert_session(sample_session("s1", None)).unwrap();
    store.insert_job(sample_job("j1", "s1")).unwrap();
    store
        .insert_observation(ObservationRecord {
            id: "obs1".to_string(),
            job_id: "j1".to_string(),
            source: "smartctl".to_string(),
            metric: "temperature".to_string(),
            value_text: "38".to_string(),
            unit: "C".to_string(),
            scope: "drive".to_string(),
        })
        .unwrap();
    let export = store.export_redacted_report("j1").unwrap();
    assert_eq!(export.observations.len(), 1);
    assert_eq!(export.observations[0].metric, "temperature");
}

//! Transactional local history store with foreign-key enforcement,
//! rollback, interrupted-job recovery, comparable-run filtering, and redacted export.

use crate::migrations::{CURRENT_SCHEMA_VERSION, MigrationDecision, evaluate_schema_version};
use crate::types::{
    ChunkRecord, ComparisonResult, DeletionOutcome, EventRecord, IdentityConfidence, JobRecord,
    ManifestRecord, MediaRecord, ObservationRecord, RedactedReportExport, SessionRecord,
};
use flashscope_core::summary::parse_count;
use std::collections::BTreeMap;

/// Explicit persistence errors (never silently recreates a corrupt database).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryError {
    OptInRequired,
    ReadOnlyFutureSchema(u32),
    CorruptedDatabasePreserved,
    ForeignKeyViolation(&'static str),
    DuplicatePrimaryKey(&'static str),
    InvalidByteCount(String),
    AmbiguousIdentityMergeBlocked,
    NotFound(&'static str),
    SimulatedMigrationFailure,
}

#[derive(Clone, Debug)]
struct StoreState {
    schema_version: u32,
    media: BTreeMap<String, MediaRecord>,
    sessions: BTreeMap<String, SessionRecord>,
    jobs: BTreeMap<String, JobRecord>,
    events: BTreeMap<(String, u64), EventRecord>,
    observations: BTreeMap<String, ObservationRecord>,
    manifests: BTreeMap<String, ManifestRecord>,
    chunks: BTreeMap<(String, u64), ChunkRecord>,
}

/// Isolated local history repository (pure in-memory transactional engine).
/// Designed to sit behind a `rusqlite` adapter once `Cargo.lock` pins `rusqlite`.
#[derive(Clone, Debug)]
pub struct HistoryStore {
    opt_in_enabled: bool,
    read_only: bool,
    corrupted: bool,
    state: StoreState,
}

impl HistoryStore {
    /// Open or initialize an isolated history store.
    pub fn open(
        observed_version: Option<u32>,
        integrity_ok: bool,
        opt_in_enabled: bool,
    ) -> Result<Self, HistoryError> {
        match evaluate_schema_version(observed_version, integrity_ok) {
            MigrationDecision::RefuseCorruptDatabase => {
                Err(HistoryError::CorruptedDatabasePreserved)
            }
            MigrationDecision::OpenReadOnlyFutureSchema(v) => Ok(Self {
                opt_in_enabled,
                read_only: true,
                corrupted: false,
                state: StoreState {
                    schema_version: v,
                    media: BTreeMap::new(),
                    sessions: BTreeMap::new(),
                    jobs: BTreeMap::new(),
                    events: BTreeMap::new(),
                    observations: BTreeMap::new(),
                    manifests: BTreeMap::new(),
                    chunks: BTreeMap::new(),
                },
            }),
            MigrationDecision::UpToDate | MigrationDecision::MigrateFrom(_) => Ok(Self {
                opt_in_enabled,
                read_only: false,
                corrupted: false,
                state: StoreState {
                    schema_version: CURRENT_SCHEMA_VERSION,
                    media: BTreeMap::new(),
                    sessions: BTreeMap::new(),
                    jobs: BTreeMap::new(),
                    events: BTreeMap::new(),
                    observations: BTreeMap::new(),
                    manifests: BTreeMap::new(),
                    chunks: BTreeMap::new(),
                },
            }),
        }
    }

    pub fn schema_version(&self) -> u32 {
        self.state.schema_version
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    fn ensure_writable(&self) -> Result<(), HistoryError> {
        if self.corrupted {
            return Err(HistoryError::CorruptedDatabasePreserved);
        }
        if self.read_only {
            return Err(HistoryError::ReadOnlyFutureSchema(
                self.state.schema_version,
            ));
        }
        if !self.opt_in_enabled {
            return Err(HistoryError::OptInRequired);
        }
        Ok(())
    }

    /// Attempt a migration with automatic rollback on failure, preserving existing data.
    pub fn attempt_migration(&mut self, fail_midway: bool) -> Result<(), HistoryError> {
        let backup = self.state.clone();
        if fail_midway {
            self.state = backup;
            return Err(HistoryError::SimulatedMigrationFailure);
        }
        self.state.schema_version = CURRENT_SCHEMA_VERSION;
        Ok(())
    }

    /// Execute a closure transactionally; any error rolls back all mutations.
    pub fn transaction<F, T>(&mut self, f: F) -> Result<T, HistoryError>
    where
        F: FnOnce(&mut Self) -> Result<T, HistoryError>,
    {
        self.ensure_writable()?;
        let snapshot = self.state.clone();
        match f(self) {
            Ok(val) => Ok(val),
            Err(err) => {
                self.state = snapshot;
                Err(err)
            }
        }
    }

    pub fn insert_media(&mut self, record: MediaRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        if self.state.media.contains_key(&record.local_id) {
            return Err(HistoryError::DuplicatePrimaryKey("media.local_id"));
        }
        self.state.media.insert(record.local_id.clone(), record);
        Ok(())
    }

    pub fn insert_session(&mut self, record: SessionRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        if let Some(mid) = &record.media_id
            && !self.state.media.contains_key(mid)
        {
            return Err(HistoryError::ForeignKeyViolation("sessions.media_id"));
        }
        if self.state.sessions.contains_key(&record.id) {
            return Err(HistoryError::DuplicatePrimaryKey("sessions.id"));
        }
        self.state.sessions.insert(record.id.clone(), record);
        Ok(())
    }

    pub fn link_session_to_media(
        &mut self,
        session_id: &str,
        media_id: &str,
        confidence: IdentityConfidence,
    ) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        if confidence != IdentityConfidence::Strong {
            return Err(HistoryError::AmbiguousIdentityMergeBlocked);
        }
        if !self.state.media.contains_key(media_id) {
            return Err(HistoryError::ForeignKeyViolation("sessions.media_id"));
        }
        let sess = self
            .state
            .sessions
            .get_mut(session_id)
            .ok_or(HistoryError::NotFound("session"))?;
        sess.media_id = Some(media_id.to_string());
        Ok(())
    }

    pub fn unlink_session(&mut self, session_id: &str) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        let sess = self
            .state
            .sessions
            .get_mut(session_id)
            .ok_or(HistoryError::NotFound("session"))?;
        sess.media_id = None;
        Ok(())
    }

    pub fn insert_job(&mut self, record: JobRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        let _ = parse_count(&record.verified_bytes_text)
            .map_err(|_| HistoryError::InvalidByteCount(record.verified_bytes_text.clone()))?;
        let _ = parse_count(&record.mismatch_bytes_text)
            .map_err(|_| HistoryError::InvalidByteCount(record.mismatch_bytes_text.clone()))?;
        if !self.state.sessions.contains_key(&record.session_id) {
            return Err(HistoryError::ForeignKeyViolation("jobs.session_id"));
        }
        if self.state.jobs.contains_key(&record.id) {
            return Err(HistoryError::DuplicatePrimaryKey("jobs.id"));
        }
        self.state.jobs.insert(record.id.clone(), record);
        Ok(())
    }

    pub fn insert_event(&mut self, record: EventRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        if !self.state.jobs.contains_key(&record.job_id) {
            return Err(HistoryError::ForeignKeyViolation("events.job_id"));
        }
        let key = (record.job_id.clone(), record.sequence);
        if self.state.events.contains_key(&key) {
            return Err(HistoryError::DuplicatePrimaryKey(
                "events.(job_id,sequence)",
            ));
        }
        self.state.events.insert(key, record);
        Ok(())
    }

    pub fn insert_observation(&mut self, record: ObservationRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        if !self.state.jobs.contains_key(&record.job_id) {
            return Err(HistoryError::ForeignKeyViolation("observations.job_id"));
        }
        if self.state.observations.contains_key(&record.id) {
            return Err(HistoryError::DuplicatePrimaryKey("observations.id"));
        }
        self.state.observations.insert(record.id.clone(), record);
        Ok(())
    }

    pub fn insert_manifest(&mut self, record: ManifestRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        let _ = parse_count(&record.chunk_size_text)
            .map_err(|_| HistoryError::InvalidByteCount(record.chunk_size_text.clone()))?;
        if !self.state.jobs.contains_key(&record.job_id) {
            return Err(HistoryError::ForeignKeyViolation("manifests.job_id"));
        }
        if self.state.manifests.contains_key(&record.id) {
            return Err(HistoryError::DuplicatePrimaryKey("manifests.id"));
        }
        self.state.manifests.insert(record.id.clone(), record);
        Ok(())
    }

    pub fn insert_chunk(&mut self, record: ChunkRecord) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        let _ = parse_count(&record.length_text)
            .map_err(|_| HistoryError::InvalidByteCount(record.length_text.clone()))?;
        if !self.state.manifests.contains_key(&record.manifest_id) {
            return Err(HistoryError::ForeignKeyViolation("chunks.manifest_id"));
        }
        let key = (record.manifest_id.clone(), record.ordinal);
        if self.state.chunks.contains_key(&key) {
            return Err(HistoryError::DuplicatePrimaryKey(
                "chunks.(manifest_id,ordinal)",
            ));
        }
        self.state.chunks.insert(key, record);
        Ok(())
    }

    /// On restart after crash, transition any unfinished `is_running` jobs to `interrupted`
    /// without ever resuming writes automatically.
    pub fn recover_interrupted_jobs(&mut self) -> Vec<String> {
        let mut recovered = Vec::new();
        for (id, job) in &mut self.state.jobs {
            if job.is_running {
                job.is_running = false;
                job.state = "interrupted".to_string();
                recovered.push(id.clone());
            }
        }
        recovered
    }

    /// Evaluate whether two jobs are comparable based on identity, method, and environment.
    pub fn compare_runs(
        &self,
        left_job_id: &str,
        right_job_id: &str,
    ) -> Result<ComparisonResult, HistoryError> {
        let left = self
            .state
            .jobs
            .get(left_job_id)
            .ok_or(HistoryError::NotFound("left_job"))?;
        let right = self
            .state
            .jobs
            .get(right_job_id)
            .ok_or(HistoryError::NotFound("right_job"))?;

        if left.identity_confidence == IdentityConfidence::Ambiguous
            || right.identity_confidence == IdentityConfidence::Ambiguous
        {
            return Ok(ComparisonResult {
                comparable: false,
                exclusion_reason: Some("ambiguous_device_identity".to_string()),
            });
        }
        if left.method_version != right.method_version {
            return Ok(ComparisonResult {
                comparable: false,
                exclusion_reason: Some("method_version_mismatch".to_string()),
            });
        }
        if let (Some(lb), Some(rb)) = (&left.benchmark_context, &right.benchmark_context) {
            if lb.filesystem != rb.filesystem {
                return Ok(ComparisonResult {
                    comparable: false,
                    exclusion_reason: Some("filesystem_mismatch".to_string()),
                });
            }
            if lb.connection_type != rb.connection_type {
                return Ok(ComparisonResult {
                    comparable: false,
                    exclusion_reason: Some("connection_type_mismatch".to_string()),
                });
            }
            if lb.cache_policy != rb.cache_policy {
                return Ok(ComparisonResult {
                    comparable: false,
                    exclusion_reason: Some("cache_policy_mismatch".to_string()),
                });
            }
            if lb.engine_version != rb.engine_version {
                return Ok(ComparisonResult {
                    comparable: false,
                    exclusion_reason: Some("engine_version_mismatch".to_string()),
                });
            }
            if lb.profile_id != rb.profile_id {
                return Ok(ComparisonResult {
                    comparable: false,
                    exclusion_reason: Some("benchmark_profile_mismatch".to_string()),
                });
            }
        }
        Ok(ComparisonResult {
            comparable: true,
            exclusion_reason: None,
        })
    }

    /// Export a redacted report containing allowlisted fields only (no serials, paths, or credentials).
    pub fn export_redacted_report(
        &self,
        job_id: &str,
    ) -> Result<RedactedReportExport, HistoryError> {
        let job = self
            .state
            .jobs
            .get(job_id)
            .ok_or(HistoryError::NotFound("job"))?;
        let observations = self
            .state
            .observations
            .values()
            .filter(|o| o.job_id == job_id)
            .cloned()
            .collect();
        Ok(RedactedReportExport {
            export_version: 1,
            job_id: job.id.clone(),
            operation: job.operation.clone(),
            method_version: job.method_version.clone(),
            state: job.state.clone(),
            verified_bytes_text: job.verified_bytes_text.clone(),
            mismatch_bytes_text: job.mismatch_bytes_text.clone(),
            verdict: job.verdict.clone(),
            observations,
        })
    }

    /// Delete a single run and its dependent records; warns if deleting the last manifest.
    pub fn delete_run(&mut self, job_id: &str) -> Result<DeletionOutcome, HistoryError> {
        self.ensure_writable()?;
        if self.state.jobs.remove(job_id).is_none() {
            return Err(HistoryError::NotFound("job"));
        }
        self.state.events.retain(|(jid, _), _| jid != job_id);
        self.state.observations.retain(|_, o| o.job_id != job_id);

        let removed_manifests: Vec<String> = self
            .state
            .manifests
            .iter()
            .filter(|(_, m)| m.job_id == job_id)
            .map(|(id, _)| id.clone())
            .collect();
        for mid in &removed_manifests {
            self.state.manifests.remove(mid);
            self.state.chunks.retain(|(cmid, _), _| cmid != mid);
        }

        let last_manifest_warning =
            !removed_manifests.is_empty() && self.state.manifests.is_empty();
        Ok(DeletionOutcome {
            deleted_job: true,
            last_manifest_warning,
        })
    }

    /// Complete local purge of all history records.
    pub fn purge_all(&mut self) -> Result<(), HistoryError> {
        self.ensure_writable()?;
        self.state.media.clear();
        self.state.sessions.clear();
        self.state.jobs.clear();
        self.state.events.clear();
        self.state.observations.clear();
        self.state.manifests.clear();
        self.state.chunks.clear();
        Ok(())
    }

    pub fn job(&self, id: &str) -> Option<&JobRecord> {
        self.state.jobs.get(id)
    }

    pub fn session(&self, id: &str) -> Option<&SessionRecord> {
        self.state.sessions.get(id)
    }

    pub fn media_count(&self) -> usize {
        self.state.media.len()
    }

    pub fn job_count(&self) -> usize {
        self.state.jobs.len()
    }
}

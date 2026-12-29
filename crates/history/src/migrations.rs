//! Versioned SQLite schema DDL and migration guards for `FS-013`.
//! Mirrors the table design in `docs/contracts.md`.

/// Current supported local history schema version.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Initial SQLite DDL for the local history database (`rusqlite` backend target).
pub const MIGRATION_0001_SQL: &str = r#"
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_utc TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS media (
    local_id TEXT PRIMARY KEY,
    user_alias TEXT,
    match_quality TEXT NOT NULL,
    created_utc TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS sessions (
    id TEXT PRIMARY KEY,
    media_id TEXT REFERENCES media(local_id) ON DELETE SET NULL,
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    topology_digest TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS jobs (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    operation TEXT NOT NULL,
    method_version TEXT NOT NULL,
    state TEXT NOT NULL,
    started_utc TEXT NOT NULL,
    finished_utc TEXT
);
CREATE TABLE IF NOT EXISTS events (
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    sequence INTEGER NOT NULL,
    elapsed_ms INTEGER NOT NULL,
    kind TEXT NOT NULL,
    safe_payload TEXT NOT NULL,
    PRIMARY KEY (job_id, sequence)
);
CREATE TABLE IF NOT EXISTS observations (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    metric TEXT NOT NULL,
    value_text TEXT NOT NULL,
    unit TEXT NOT NULL,
    scope TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS manifests (
    id TEXT PRIMARY KEY,
    job_id TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    version INTEGER NOT NULL,
    algorithm TEXT NOT NULL,
    chunk_size TEXT NOT NULL,
    root_digest TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS chunks (
    manifest_id TEXT NOT NULL REFERENCES manifests(id) ON DELETE CASCADE,
    ordinal INTEGER NOT NULL,
    length_text TEXT NOT NULL,
    digest TEXT NOT NULL,
    PRIMARY KEY (manifest_id, ordinal)
);
CREATE TABLE IF NOT EXISTS comparisons (
    id TEXT PRIMARY KEY,
    left_job TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    right_job TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
    comparable INTEGER NOT NULL,
    exclusion_reason TEXT
);
"#;

/// Migration check outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MigrationDecision {
    UpToDate,
    MigrateFrom(u32),
    OpenReadOnlyFutureSchema(u32),
    RefuseCorruptDatabase,
}

/// Evaluate schema version transition without ever downgrading or silently recreating.
pub fn evaluate_schema_version(
    observed_version: Option<u32>,
    integrity_ok: bool,
) -> MigrationDecision {
    if !integrity_ok {
        return MigrationDecision::RefuseCorruptDatabase;
    }
    match observed_version {
        None | Some(0) => MigrationDecision::MigrateFrom(0),
        Some(v) if v == CURRENT_SCHEMA_VERSION => MigrationDecision::UpToDate,
        Some(v) if v < CURRENT_SCHEMA_VERSION => MigrationDecision::MigrateFrom(v),
        Some(v) => MigrationDecision::OpenReadOnlyFutureSchema(v),
    }
}

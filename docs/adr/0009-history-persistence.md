# ADR-0009: Local History Persistence & SQLite (`rusqlite`) Boundary

- **Date:** 2026-12-29
- **Status:** Proposed
- **Context:** `FS-013` requires transactional local history, foreign-key enforcement, versioned migrations, rollback, and redacted export without cloud sync or raw identifier leakage.
- **Decision:** Model the full transactional repository, DDL (`MIGRATION_0001_SQL`), and invariants in `crates/history` using pure Rust + `serde_json` (already in `Cargo.lock`), and target `rusqlite` (MIT, bundled SQLite) for the concrete disk-backed SQLite driver once `Cargo.lock` can be updated in a Rust-equipped environment.
- **Alternatives:** `sqlx` (heavier async runtime footprint) or custom file persistence (lacks SQLite's ACID/FK guarantees).
- **Consequences:** `crates/history` compiles and passes all 30+ tests offline today; binding `rusqlite` requires a single reviewed `Cargo.lock` update.

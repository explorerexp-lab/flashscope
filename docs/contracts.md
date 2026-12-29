# Contracts and local persistence

## Fixture milestone

The first public interface is a small redacted result summary. [Schema](../contracts/summary.schema.json) and [examples](../fixtures) use version 1. This is a projection of one check, never a global health record. Later full reports wrap summaries with measurement context under a separately versioned contract.

| Field | Semantics |
|---|---|
| schema_version | Integer 1. Reject unknown versions |
| source | fixture or observed. Fixture commands must force fixture |
| operation | inspect or verify |
| state | completed, cancelled, failed, interrupted or refused |
| reported_bytes | OS claim, nullable |
| planned_bytes | Payload targeted for verification, nullable on inspection |
| verified_bytes | Distinct payload bytes compared successfully |
| mismatch_bytes | Distinct bytes confirmed different, excluding unreadable bytes |
| findings | Unique enumerated codes. Unknown codes reject import |
| verdict | Derived with the precedence below |

Byte counts are non-negative canonical decimal strings up to unsigned 64-bit maximum. Avoid JavaScript precision loss. No signs, spaces, leading zeroes or exponent notation. Use checked addition. A summary cannot map a single sector error to a made-up byte count. If a tool reports only affected blocks, preserve the block finding separately and omit a byte-level success claim.

## Reduction rules for v1 summary

1. Reject invalid fields, unknown keys, noncanonical counts, inconsistent coverage or duplicate codes. Recompute verdict on import. Reject any supplied verdict that disagrees.
2. Inspection has null plan, zero verified and mismatch counts and only optional telemetry_unavailable. Verification requires a positive plan no larger than reported bytes if known. Successful plus mismatched bytes cannot exceed plan. Inspection cannot assert a verification pass.
3. A nonzero mismatch count requires data_mismatch and conversely. Confirmed mismatch or address_alias yields unsafe even after cancellation. read_error yields attention if no stronger evidence exists.
4. Otherwise a non-completed state, coverage gap or missing_payload yields incomplete. A completed inspection yields unknown. A completed verification covering the entire plan without findings yields passed_scope. Verification cannot use telemetry_unavailable. A missing payload requires a coverage gap.
5. Never aggregate passed_scope into whole-drive health. A job completing its procedure can still discover corruption. A refusal has no measured data or findings.

See [methods](methods.md) for the richer evidence needed before any real measurements. The sample checker enforces this summary subset. It is not an engine parser.

## Proposed internal records

- Observation carries producer, version, field, value, unit, scope, source category, UTC timestamp and optional uncertainty. Hardware values retain their original units.
- Extent carries a coordinate space (file or logical address), object ID, half-open start and end, attempt ID and result. Merge overlaps within one outcome. Never double-count retries. Conflicting reads preserve both observations and raise instability.
- Job plan carries session, generation, operation, parameters, budget, preconditions and approval expiry. Consent is ephemeral and never accepted from a report.
- Full report includes summary, tool versions, method ID, test conditions, coverage gaps, findings, recommendations and redaction version. An imported report is inert data.

## SQLite proposal for FS-013

| Table | Key and minimum columns |
|---|---|
| media | local_id PK, user_alias, match_quality, created_utc |
| sessions | id PK, nullable media_id FK, generation, platform, topology_digest |
| jobs | id PK, session_id FK, operation, method_version, state, started_utc, finished_utc |
| events | composite PK job_id + sequence, elapsed_ms, kind, safe_payload |
| observations | id PK, job_id FK, source, metric, value_text, unit, scope |
| manifests | id PK, job_id FK, version, algorithm, chunk_size, root_digest |
| chunks | composite PK manifest_id + ordinal, length_text, digest |
| comparisons | id PK, left_job, right_job, comparable, exclusion_reason |

Store unsigned byte totals as canonical text and compare with checked application arithmetic. Enable foreign keys. Commit terminal events and verdict atomically. Use numbered migrations with pre-migration backup and rollback tests. Unsupported future schema opens read-only or refuses safely. Keep the database in a private per-user application directory outside test media. Never persist credentials or raw stdout by default.

History is opt-in. Explain that a retention baseline needs storage or export. Allow unlinking, single-run deletion and complete local purge. Warn before removing the last manifest. Export only allowlisted fields. Do not promise secure erasure of SQLite pages or backups.

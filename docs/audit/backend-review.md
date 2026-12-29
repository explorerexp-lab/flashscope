# Independent Backend Source Audit (`FS-017` Read-Only Review)

This read-only review inspects the Rust backend crates, adapters, platform discovery modules, and the Tauri 2 simulation bridge on `origin/qa-desktop` (`64288b4`). No Rust source files were modified.

## Confirmed Findings

### `AUDIT-BE-001` (P2) — `start_simulated_job` overwrites an already-running job on the same device
- **File:** [lib.rs](../../apps/desktop/src-tauri/src/lib.rs)
- **Function:** `start_simulated_job`
- **Existing behaviour:** Computes `job_id = format!("sim-{device_id}")` and calls `jobs.insert(job_id, status)` unconditionally without checking whether an entry for `job_id` is already in `"running"` or `"draining"` phase.
- **Expected behaviour:** Reject duplicate starts while a job on that target is active (matching `Error::Busy` / `Error::DuplicateJob` in [lib.rs](../../crates/app/src/lib.rs)).
- **Reproduction scenario:** Invoke `start_simulated_job("synth-usb3-flash", 1073741824, true)` twice before cancelling or finishing; the second call silently replaces the first job's progress and state.
- **Recommended correction:** Check `guard.get(&job_id)` under the same mutex lock and return `Err("job_already_active".to_string())` if `phase == "running" || phase == "draining"`.
- **Suggested regression test:** Unit test in `apps/desktop/src-tauri/src/lib.rs` calling `start_simulated_job` twice and asserting `Err`.
- **Confidence:** High (verified directly in source).

### `AUDIT-BE-002` (P2) — `cancel_simulated_job` skips `draining` and can overwrite a `finished` job
- **File:** [lib.rs](../../apps/desktop/src-tauri/src/lib.rs)
- **Function:** `cancel_simulated_job`
- **Existing behaviour:** Does not check `job.phase == "finished"` before transitioning `job.phase = "finished"` and `job.terminal_state = Some("cancelled")`, and hardcodes `reported_bytes: Some(job.planned_bytes)` rather than the device's `reported_bytes`.
- **Expected behaviour:** Reject cancellation on already-finished jobs (`Error::Finished` semantics) and expose a `draining` phase before terminal `finished`.
- **Reproduction scenario:** Start a job, transition it to `finished`, then invoke `cancel_simulated_job`; `terminal_state` is overwritten.
- **Recommended correction:** Guard `if job.phase == "finished" { return Err("job_already_finished".into()); }` and preserve device `reported_bytes` when evaluating `Evidence`.
- **Suggested regression test:** Unit test asserting `cancel_simulated_job` fails once a job is finished.
- **Confidence:** High (verified directly in source).

### `AUDIT-BE-003` (P2) — `adapters/f3` locale detection only matches 3 non-English keywords
- **File:** [parser.rs](../../adapters/f3/src/parser.rs)
- **Function:** `check_locale_and_version`
- **Existing behaviour:** Checks `"speicherplatz"`, `"daten"`, and `"erreur"` to emit `F3ParseError::UnsupportedLocale`; other localized F3 outputs (e.g., Spanish/Portuguese/Italian/Japanese) fall through to `UnexpectedFormat` instead of `UnsupportedLocale`.
- **Expected behaviour:** Report `UnsupportedLocale` consistently when non-ASCII or known localized F3 headers appear without English `Data OK:` / `Data LOST:` labels.
- **Reproduction scenario:** Pass Spanish `f3read` output to `parse_f3read_output`; returns `UnexpectedFormat` rather than `UnsupportedLocale`.
- **Recommended correction:** Broaden non-English locale detection or emit `UnsupportedLocale` when recognized non-English summary tokens appear.
- **Suggested regression test:** Add Spanish/Portuguese `f3read` fixture test asserting `F3ParseError::UnsupportedLocale`.
- **Confidence:** High (verified directly in source).

### `AUDIT-BE-004` (P3) — `crates/retention` mixes oversized-file condition into `unexpected_files`
- **File:** [verifier.rs](../../crates/retention/src/verifier.rs)
- **Function:** `verify_buffers`
- **Existing behaviour:** When `obs_len > f.expected_length_bytes`, `f.relative_name` is appended to `unexpected_files`, sharing the same field used for files absent from the manifest. Although `RetentionOutcome::UnexpectedPayload` is still returned accurately, consumers cannot distinguish an extra unknown file from a manifest file with trailing unexpected bytes without comparing against `manifest.files`.
- **Expected behaviour:** Preserve `UnexpectedPayload` outcome while optionally separating `oversized_files` or annotating the reason.
- **Reproduction scenario:** Supply a manifest file with 1 extra trailing byte; `unexpected_files` contains the known filename.
- **Recommended correction:** Consider adding `oversized_files: Vec<String>` in a future schema revision while keeping `RetentionOutcome::UnexpectedPayload`.
- **Suggested regression test:** Verify trailing-byte payload continues to yield `RetentionOutcome::UnexpectedPayload` and never `VerifiedInterval`.
- **Confidence:** High (verified directly in source).

## Positive Safety Observations Verified

- [summary.rs](../../crates/core/src/summary.rs) and [lib.rs](../../crates/app/src/lib.rs) strictly enforce verdict precedence (`unsafe` -> `attention` -> `incomplete` -> `unknown` -> `passed_scope`), monotonic sequence/clock checks, and `checked_add` progress bounds.
- [parser.rs](../../adapters/smartctl/src/parser.rs) uses `parse_u64_exact` / `parse_u128_exact` without floating-point precision loss and classifies `PermissionDenied`, `UnsupportedBridge`, `CommunicationFailure`, `Partial`, and `Unavailable` separately.
- [store.rs](../../crates/history/src/store.rs) preserves corrupt databases (`CorruptedDatabasePreserved`), blocks future-schema writes (`ReadOnlyFutureSchema`), and blocks ambiguous identity merges (`AmbiguousIdentityMergeBlocked`).

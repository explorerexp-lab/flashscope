# Repository Merge Recommendations

Do **not** blindly merge all older feature branches into `main`; `origin/qa-engines` (`0a3d8d6`) and `origin/qa-desktop` (`64288b4`) already consolidate and repair earlier branches.

## Recommended Consolidation Order

1. **Merge `fs-017-desktop-polish` -> `qa-desktop` (or directly into `integration` after Codex Tauri verification):**
   - Preserves all Codex fixes in `64288b4` (Tauri build script, icon, shared `descriptors.json`, consent expiry & scope invalidation, false-positive guard).
   - Adds `83.3%` entry bundle reduction, `42` frontend Vitest tests, Device Comparison, Expert search/sort/copy, interactive Logical Region Map, audit reports, and user documentation.
2. **Supersede / Close Obsolete Intermediate Branches (after `qa-desktop` / `qa-engines` integration):**
   - Earlier individual branches (`fs-007-linux-discovery`, `fs-009-windows-discovery`, `fs-008-macos-discovery`, `research-unified-topology`, `fs-010-smartctl-adapter`, `fs-011-f3-adapter`, `fs-012-fio-adapter`, `fs-013-history`, `fs-014-retention`, `integration-platform-engines`) are already ancestors of `origin/qa-engines` (`0a3d8d6`).
   - `origin/fs-017-desktop` (`d793d51`) is an ancestor of `origin/qa-desktop` (`64288b4`) and lacks Codex's `64288b4` fixes — do not merge `fs-017-desktop` ahead of `qa-desktop`.
3. **Pull Requests (PR #2 – PR #7):**
   - Verify whether each PR targets `main` from a pre-`qa-engines` / pre-`qa-desktop` branch; close or retarget superseded PRs once `qa-engines` and `qa-desktop` (with `fs-017-desktop-polish`) are consolidated, preserving Codex QA fixes (`0a3d8d6`, `64288b4`).

## Remaining Production Blockers

1. Pin `rusqlite` (bundled SQLite) and `blake3` in root `Cargo.lock` and wire `crates/history` / `crates/retention` into `src-tauri`.
2. Fix `AUDIT-BE-001` and `AUDIT-BE-002` in `apps/desktop/src-tauri/src/lib.rs` and run `cargo test` on `apps/desktop/src-tauri`.
3. Implement native OS collectors behind the synthetic discovery traits (`FS-007`, `FS-008`, `FS-009`) after Codex's unified topology review.

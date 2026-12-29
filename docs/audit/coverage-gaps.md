# Test & Verification Coverage Gaps

## Current Verified Coverage

- **Frontend (`apps/desktop`):** **42/42 Vitest tests passing** across [App.test.tsx](../../apps/desktop/src/App.test.tsx) (14 tests) and [App.extended.test.tsx](../../apps/desktop/src/App.extended.test.tsx) (28 tests), plus `tsc --noEmit` and `vite build`.
- **Headless Chrome Visual Matrix:** 54 combinations (`3` viewports × `2` themes × `9` views) checked with `0` console errors, `0` horizontal overflows, and `0` clipped elements.
- **Repository Docs:** `python3 scripts/check.py` passing (`50` Markdown files, `156` local links).

## Identified Gaps

1. **`apps/desktop/src-tauri` Rust Unit & IPC Tests:** Could not be executed locally because `cargo`/`rustc` are unavailable on this host. Missing test for duplicate `start_simulated_job` and post-finish `cancel_simulated_job`.
2. **Automated `axe-core` Accessibility Audit:** Blocked by offline npm proxy (`403 Forbidden` for new packages). Should be added in a connected CI or dev environment.
3. **`adapters/f3` Non-English Locale Tests:** Only German/French keywords are currently tested for `UnsupportedLocale`.
4. **Live Hardware & End-to-End Tauri WebView Tests:** Intentionally excluded in Milestone 1 (simulation-only policy).

# Safety Policy & Simulation Guardrails Review

Audited against [safety.md](../safety.md) and [contracts.md](../contracts.md).

## Verified Safety Controls

1. **Simulation Banner Visibility:** Confirmed across all 9 views, 3 desktop viewports (`1280×720`, `1440×900`, `1920×1080`), and Light/Dark themes in headless Chrome and Vitest.
2. **Protected Target Refusal (S2):** System NVMe (`synth-nvme-healthy`), shared APFS (`synth-shared-apfs`), Windows multi-extent (`synth-win-multi-extent`), Linux LUKS (`synth-linux-luks`), and read-only media (`synth-readonly`) are blocked before simulated writes.
3. **Consent Gating:**
   - Monotonic 60-second consent window expires at `>= 60_000 ms` (`App.test.tsx`).
   - Scope changes (`scopeGiB`) and device switches clear prior consent (`App.test.tsx`, `App.extended.test.tsx`).
   - Active `running`/`draining` jobs block device switching and duplicate starts (`App.extended.test.tsx`).
4. **Honest Incomplete & Unsafe Verdicts:**
   - Cancelled or partial runs evaluate to `incomplete` (or `unsafe` if corruption/alias findings are present), never `passed_scope`.
   - Missing SMART telemetry (`synth-usb-sata-no-smart`) reports `Unavailable` / `Not Reported` and never synthesizes a health score or remaining-life percentage.
5. **Tauri Capabilities:** [default.json](../../apps/desktop/src-tauri/capabilities/default.json) grants only `core:default` with zero shell, filesystem, or network permissions.

## Safety Gaps Requiring Codex Attention

- **`AUDIT-BE-001` & `AUDIT-BE-002`:** Enforce single-active-job and non-finished cancellation guards inside [lib.rs](../../apps/desktop/src-tauri/src/lib.rs) so the Rust Tauri bridge matches the frontend and `crates/app` supervisor invariants.
- **Native Rust `crates/` Integration into `src-tauri`:** `crates/history` and `crates/retention` remain unlinked from `apps/desktop/src-tauri` until `rusqlite` and `blake3` are pinned in [Cargo.lock](../../Cargo.lock).

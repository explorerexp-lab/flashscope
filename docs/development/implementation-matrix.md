# Implementation Matrix (Implemented vs. Simulated)

| Capability | Crate / Module | Status | Hardware / Live OS Execution |
| :--- | :--- | :--- | :--- |
| Summary v1 contract & verdict reducer | `crates/core/src/summary.rs` | Implemented & tested | N/A (pure logic) |
| Safety policy evaluator | `crates/core/src/policy/` | Implemented & tested | Simulated in-memory only |
| Strict JSON fixture decoder | `crates/fixtures/` | Implemented & tested | N/A (fixtures only) |
| Deterministic job supervisor | `crates/app/` | Implemented & tested | Simulated events only |
| Linux / Windows / macOS discovery | `platform/{linux,windows,macos}/` | Synthetic parsers & topology implemented | **Not live** (offline synthetic metadata only) |
| `smartctl`, `f3`, `fio` adapters | `adapters/{smartctl,f3,fio}/` | Offline parsers & profiles implemented | **No binary execution** |
| Local history & retention crates | `crates/history/`, `crates/retention/` | In-memory / trait-abstracted engines implemented | Pending `rusqlite` / `blake3` `Cargo.lock` pinning |
| Desktop UI & Tauri 2 bridge (`FS-017`) | `apps/desktop/` | Frontend polished & tested (`42` Vitest tests); Tauri bridge compiled by Codex on `qa-desktop` | **Simulation only** (no physical drive access) |

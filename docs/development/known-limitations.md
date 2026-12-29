# Known Limitations & Open Work

1. **Local Rust toolchain unavailable:** `/Users/sivanesan/Documents/Codex/...` failed with `Operation not permitted` (macOS TCC), and `rustup-init` from `static.rust-lang.org` failed with `UnknownIssuer` SSL error. Therefore `cargo fmt`, `cargo check`, `cargo clippy`, and `cargo test` could not run locally.
2. **Native OS collectors not yet implemented:** `platform/linux`, `platform/macos`, and `platform/windows` expose dependency-injection traits (`MetadataSource`, `MacOsMetadataSource`, `WindowsMetadataSource`) backed by synthetic in-memory sources. Live hardware/OS calls remain unimplemented until `FS-015`.
3. **Engine binaries never executed:** `adapters/smartctl`, `adapters/f3`, and `adapters/fio` are parser/planner-only; no subprocess execution or hardware probing is implemented.
4. **`rusqlite` and `blake3` integration:** `crates/history` and `crates/retention` define the full repository/DDL and `ChunkHasher` port using `std` + `serde_json` so `Cargo.lock` remains valid offline; `rusqlite` and `blake3` must be pinned via `cargo update` in an online Rust environment.
5. **F3 S2 subprocess safety:** As documented in [f3-safety-feasibility.md](../research/f3-safety-feasibility.md), path-based `f3write` subprocess invocation cannot pin an open directory FD and remains disabled for production S2 writes.

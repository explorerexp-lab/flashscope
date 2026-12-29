# Workspace Integration Status

All new crates are registered in [Cargo.toml](../../Cargo.toml) and [Cargo.lock](../../Cargo.lock) on `integration-platform-engines`.

| Crate | Path | Workspace Member | Dependencies |
|---|---|---|---|
| `flashscope-platform-linux` | `platform/linux` | Yes (from `FS-007`) | `std` only |
| `flashscope-platform-windows` | `platform/windows` | Yes | `std` only |
| `flashscope-platform-macos` | `platform/macos` | Yes | `std` only |
| `flashscope-adapter-smartctl` | `adapters/smartctl` | Yes | `serde`, `serde_json` |
| `flashscope-adapter-f3` | `adapters/f3` | Yes | `std` only |
| `flashscope-adapter-fio` | `adapters/fio` | Yes | `serde`, `serde_json` |
| `flashscope-history` | `crates/history` | Yes | `flashscope-core`, `serde`, `serde_json` |
| `flashscope-retention` | `crates/retention` | Yes | `serde`, `serde_json` |

> [!IMPORTANT]
> Local `cargo` / `rustc` was unavailable on this host, so Rust compilation, `rustfmt`, `clippy`, and `cargo test` must be verified via GitHub Actions CI or Codex's Rust environment.

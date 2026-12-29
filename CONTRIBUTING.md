# Contributing

The maintainer must confirm licensing and a private disclosure channel before inviting public contributions. Until then use these conventions for local work.

## Development loop

Use stable Rust with Cargo, rustfmt and Clippy from FS-001 onward. The bootstrap was tested with Rust 1.101.0 (edition 2024) on macOS arm64. CI uses stable Rust on Ubuntu, macOS and Windows. Use the committed workspace lockfile for applications. The documentation checker uses only Python's standard library.

```sh
python3 scripts/check.py
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Run from the root. No administrator privileges or attached drives are required. Use mocked clocks, generated identifiers and private temporary directories. Do not change a user's global toolchain settings.

## Review

One focused PR per ticket. Include new failure tests and document any schema or CLI change. For new dependencies record upstream URL, exact revision, SPDX expression, purpose, alternatives, platform support and distribution obligations. Require another reviewer for privilege boundaries, write paths and verdict changes. An agent's own review does not satisfy that gate.

Prefer a small upstream fix over a permanent fork. Keep a patch register with upstream issue, pinned base, tests and removal criteria. Public compatibility entries must distinguish simulated, observed and independently reproduced behaviour. Remove identifiers from submitted evidence.

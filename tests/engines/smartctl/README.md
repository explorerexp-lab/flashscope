# smartctl Synthetic Test Fixtures (`FS-010`)

All 30 deterministic tests in `adapters/smartctl/tests/smartctl_parser.rs` use synthetic `smartctl --json` payloads without executing `smartctl` or probing physical storage.

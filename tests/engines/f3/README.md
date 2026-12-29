# F3 Synthetic Test Fixtures (`FS-011`)

All 26 deterministic tests in `adapters/f3/tests/f3_parser.rs` use synthetic `f3write`/`f3read` output strings without executing `f3write`, `f3read`, `f3probe`, `f3fix`, or `f3brew`.

# Linux Synthetic Discovery Fixtures (`FS-007`)

This directory reserves fixture space for offline Linux storage discovery tests. All 27 deterministic test cases in `platform/linux/tests/linux_discovery.rs` run purely on in-memory synthetic `RawLinuxSnapshot` data without reading live `/sys` or `/proc`.

# macOS Synthetic Discovery Fixtures (`FS-008`)

All 36 deterministic test cases in `platform/macos/tests/macos_discovery.rs` run purely on in-memory synthetic `RawMacOsSnapshot` data without accessing Disk Arbitration, IOKit, `diskutil`, or live hardware.

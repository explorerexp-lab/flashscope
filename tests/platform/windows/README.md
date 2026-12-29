# Windows Synthetic Discovery Fixtures (`FS-009`)

This directory reserves fixture space for offline Windows storage discovery tests. All 36 deterministic test cases in `platform/windows/tests/windows_discovery.rs` run purely on in-memory synthetic `RawWindowsSnapshot` data without executing Win32, SetupAPI, WMI, or `DeviceIoControl` calls.

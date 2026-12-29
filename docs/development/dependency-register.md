# Dependency Register

No unpinned third-party crates were added to [Cargo.lock](../../Cargo.lock) during this session. All new crates use either `std` only or the already-pinned `serde` (`1.0.230`) and `serde_json` (`1.0.157`) crates.

## Planned Future Dependencies (Pending Online `Cargo.lock` Resolution)

| Crate | Purpose | License | Target Ticket |
|---|---|---|---|
| `rusqlite` (bundled SQLite) | Disk-backed ACID SQLite persistence behind `crates/history` | `MIT` | `FS-013` native backend |
| `blake3` | Official BLAKE3 cryptographic hashing behind `ChunkHasher` in `crates/retention` | `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception` | `FS-014` production hasher |
| `windows` / `windows-sys` | Native Win32 IOCTLs, `CM_Register_Notification`, WMI `MSFT_VirtualDisk` | `MIT OR Apache-2.0` | `FS-009` native collector |
| `objc2-disk-arbitration` / `IOKit` | Native macOS `DiskArbitration` and `IOKit` collector | `MIT OR Apache-2.0` | `FS-008` native collector |
| `udev` | Native Linux `libudev` device monitor and property reader | `MIT` | `FS-007` native collector |

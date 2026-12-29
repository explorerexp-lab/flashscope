# Rust Ecosystem Dependency Evaluation

This document evaluates open-source Rust crates for cross-platform storage discovery (`FS-007`, `FS-008`, `FS-009`). All assessments are based on upstream repository metadata and documentation; no dependencies have been added to `Cargo.toml`.

## Summary Comparison

| Crate | License | Maintenance | Platforms | Runtime / System Deps | Suitability for FlashScope |
|---|---|---|---|---|---|
| `nusb` | MIT OR Apache-2.0 | Active (pure Rust) | Linux, macOS, Windows | None (uses OS USB APIs directly) | **Optional enrichment only** (USB descriptors; cannot map to volumes/disks alone) |
| `windows` / `windows-sys` | MIT OR Apache-2.0 | Active (Microsoft official) | Windows | Windows SDK / Win32 DLLs (`cfgmgr32`, `setupapi`, `kernel32`) | **Recommended for `FS-009`** (`windows-sys` for minimal footprint, or `windows` for COM/WMI `MSFT_VirtualDisk`) |
| `sysinfo` | MIT | Active | Linux, macOS, Windows | C/OS APIs | **Not recommended as primary topology source** (lacks `VOLUME_DISK_EXTENTS`, APFS container siblings, `dm-slaves`, and hotplug) |
| `udev` (`Smithay/udev-rs`) | MIT | Active | Linux | System `libudev` (`libudev-sys` / `pkg-config`) | **Recommended for `FS-007`** (or direct `sysfs` + netlink if avoiding `libudev` C link) |
| `zbus` | MIT | Active (pure Rust) | Linux / Unix | D-Bus daemon (`udisksd` optional) | **Optional enrichment** for `UDisks2` (`FS-007`); avoid making `udisksd` mandatory |
| `objc2-disk-arbitration` | MIT OR Apache-2.0 | Active (`madsmtm/objc2`) | macOS | `DiskArbitration.framework` | **Recommended for `FS-008`** (modern, maintained bindings) |
| `core-foundation` | MIT OR Apache-2.0 | Active (`servo/core-foundation-rs`) | macOS | `CoreFoundation.framework` | **Recommended for `FS-008`** (if pairing with `io-kit-sys` or `CFDictionary` lookups) |
| `io-kit-sys` | MIT OR Apache-2.0 | Low / stable (`icholy/io-kit-sys`) | macOS | `IOKit.framework` | **Usable with caution** (thin `bindgen` FFI; consider `objc2-io-kit` or small audited FFI shim if `io-kit-sys` lags) |

## Detailed Crate Evaluations

### 1. `nusb`
- **Repository:** `kevinmehall/nusb` · **License:** `MIT OR Apache-2.0`
- **Capabilities:** Pure-Rust cross-platform USB device enumeration, descriptor inspection (`VID`/`PID`, serial string, bus/port topology), and hotplug watch without `libusb`.
- **Limitations & Risks:** USB descriptors do **not** map to OS block devices, volumes, or mount points (`docs/architecture.md` notes this explicitly). Unprivileged USB device opening can fail on Linux without udev rules, though bus/descriptor enumeration works.
- **Verdict:** Use only for optional USB bridge/descriptor enrichment, never as a primary disk-identity source.

### 2. `windows` / `windows-sys`
- **Repository:** `microsoft/windows-rs` · **License:** `MIT OR Apache-2.0`
- **Capabilities:** Official Microsoft Win32/COM projections covering `DeviceIoControl`, `VOLUME_DISK_EXTENTS`, `STORAGE_PROPERTY_QUERY`, `FindFirstVolumeW`, `SetupDi*`, `CM_Register_Notification`, and WMI (`IWbemServices` for `Root\Microsoft\Windows\Storage`).
- **Limitations & Risks:** `windows` pulls in COM/WinRT helpers and increases compile time; `windows-sys` is lighter for Win32 IOCTLs, while `windows` simplifies WMI/COM queries for `MSFT_VirtualDisk`. Requires careful `unsafe` encapsulation inside `platform/windows` (`crates/core` remains `unsafe_code = "forbid"`).
- **Verdict:** Primary dependency for `FS-009`.

### 3. `sysinfo`
- **Repository:** `GuillaumeGomez/sysinfo` · **License:** `MIT`
- **Capabilities:** Cross-platform disk list (`name`, `mount_point`, `file_system`, `total_space`, `available_space`, `is_removable`).
- **Limitations & Risks:** Abstracts away the exact topology edges FlashScope's safety policy requires: no `VOLUME_DISK_EXTENTS` count, no Storage Spaces pool detection, no APFS shared-container sibling check, no Linux `dm-`/`slaves` graph or `mountinfo` bind-mount root, and no hotplug generation tracking.
- **Verdict:** Unsuitable for S2 safety-critical topology resolution.

### 4. `udev` (`libudev-sys`)
- **Repository:** `Smithay/udev-rs` · **License:** `MIT`
- **Capabilities:** Safe RAII Rust wrapper over `libudev` (`Context`, `Enumerator`, `Device`, `MonitorBuilder`) for Linux device properties and hotplug events.
- **Limitations & Risks:** Requires `libudev-dev` (`systemd-udevd`) at build and runtime; dynamically links C `libudev`. Minimal containers without `udevd` will lack `udev` database properties.
- **Verdict:** Suitable for `FS-007` alongside direct `sysfs` (`/sys/class/block/*/slaves`) and `/proc/self/mountinfo` readers, with graceful fallback when `udev` properties are absent.

### 5. `zbus`
- **Repository:** `z-galaxy/zbus` · **License:** `MIT`
- **Capabilities:** Pure-Rust D-Bus client/server; can query `org.freedesktop.UDisks2` `ObjectManager` without `libdbus` C bindings.
- **Limitations & Risks:** Async-first runtime footprint (`tokio` or `async-io` / `zbus::blocking`) and depends on `udisksd` running on the host.
- **Verdict:** Optional enrichment only; `FS-007` must not fail on headless systems lacking `UDisks2`.

### 6. macOS Bindings (`objc2-disk-arbitration`, `core-foundation`, `io-kit-sys`)
- **Repositories:** `madsmtm/objc2`, `servo/core-foundation-rs`, `icholy/io-kit-sys` · **Licenses:** `MIT OR Apache-2.0`
- **Capabilities:** `objc2-disk-arbitration` provides modern, actively maintained bindings to `DiskArbitration.framework`; `core-foundation` provides `CFDictionary`/`CFString`/`CFBoolean` wrappers; `io-kit-sys` provides raw FFI to `IORegistryEntryGetParentEntry` and `IOServiceGetMatchingServices`.
- **Limitations & Risks:** `io-kit-sys` is low-level `unsafe` FFI and sees infrequent updates; `objc2-io-kit` (in the `objc2` workspace) or a minimal audited `extern "C"` shim for the ~6 needed `IOKit` functions should be compared during `FS-008` review to minimize transitive dependencies.

## Dependency Governance Reminder

Per [CONTRIBUTING.md](../../../CONTRIBUTING.md), any dependency added in `FS-007`–`FS-009` must record upstream URL, exact revision, SPDX expression, purpose, alternatives, platform support, and distribution obligations in its PR, and keep `crates/core` completely dependency-free.

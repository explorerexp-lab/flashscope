# Upstream integration and research register

These are upstream candidates and design references. No version has been approved for redistribution. Recheck source headers, release archives and transitive dependencies at the exact revision selected.

| Candidate | Integration decision | Evidence and open question |
|---|---|---|
| [F3](https://github.com/AltraMayor/f3) | Evaluate f3write and f3read as separate subprocesses | GPL-3.0 repository label. [Usage](https://github.com/AltraMayor/f3/blob/master/doc/usage.rst) covers file collisions and corruption. Prove bounds and mount safety on each OS |
| [fio](https://github.com/axboe/fio) | Fixed profiles and JSON output | [Source](https://github.com/axboe/fio/blob/master/fio.c) contains GPL v2 language. Check build options and linked libraries |
| [smartmontools](https://github.com/smartmontools/smartmontools) | Optional smartctl adapter | [smartctl source](https://github.com/smartmontools/smartmontools/blob/main/src/smartctl.cpp) carries GPL-2.0-or-later. Check full distribution separately |
| [nusb](https://github.com/kevinmehall/nusb) | Evaluate Rust enumeration API | Validate features and supported targets. A USB descriptor does not establish disk identity |
| [USB IDs](https://github.com/usbids/usbids) | Optional vendor names | Audit database header and update provenance separately from code |
| [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) | Candidate manifest hash | Verify official vectors and pin algorithm identifier |
| [VeryFlashy](https://github.com/dlenski/veryflashy) | Research reference only | Upstream warns of corruption risk. No probe integration |

## Runner requirements

Use an allowlisted executable with a recorded version and digest. Pass a fixed argument vector without a shell. Use a private working directory, explicit locale, scrubbed environment and no user-supplied job files. Validate the engine identity before parsing. Cap buffered output, stream bounded records and reject unexpected units or versions. Report a specific unsupported reason. Never retry with broader privileges.

### smartctl

Use documented read-only information requests for known devices. Parse JSON and the process status separately. The [manual](https://man.archlinux.org/man/smartctl.8.en) describes a bitmask. For ATA, distinguish invocation/open/command problems from failing status, thresholds and historical logs. Preserve simultaneous flags. An old error-log entry alone does not prove current failure. Do not apply ATA meanings indiscriminately to NVMe or SCSI. No automatic bridge guessing, SMART enabling or self-test initiation.

### fio

Use one dedicated, bounded job file target under the S2 policy. Allow no raw paths or arbitrary jobs. Parse final JSON using a versioned unit map. Prefer explicit bytes-per-second fields. Parse interval logs separately from cumulative snapshots. Never concatenate status JSON and treat it as a single document. See [fio output and logging](https://fio.readthedocs.io/en/latest/fio_doc.html).

### F3

Create a fresh directory for each approved run. Record start and end file numbers, file sizes and actual total. Reconcile expected files before reading. Missing files, unreadable data, overwritten content and altered data are distinct outcomes. Do not infer success from exit code or a single text line. Reject unfamiliar locales. Exclude f3probe, f3fix and f3brew in v1. Upstream Windows build and raw-device capability differ from Linux. Do not substitute an unreviewed port.

## Additional references

- [GNOME Disks](https://apps.gnome.org/DiskUtility/) illustrates integrated workflows. [Scrutiny](https://github.com/AnalogJ/scrutiny) illustrates SMART history. [Balena drivelist](https://github.com/balena-io-modules/drivelist) illustrates cross-platform discovery.
- [Windows extents](https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ns-winioctl-volume_disk_extents), [file caching](https://learn.microsoft.com/en-us/windows/desktop/FileIO/file-caching) and [reliability counters](https://learn.microsoft.com/en-us/powershell/module/storage/get-storagereliabilitycounter) guide Windows validation.
- [Apple Disk Arbitration](https://developer.apple.com/library/archive/documentation/DriversKernelHardware/Conceptual/DiskArbitrationProgGuide/index.html) and [UDisks ATA](https://storaged.org/doc/udisks2-api/2.11.0/gdbus-org.freedesktop.UDisks2.Drive.Ata.html) guide platform adapters.
- [GNU ddrescue](https://www.gnu.org/software/ddrescue/) is a future imaging candidate. [NIST SP 800-88 Rev. 2](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-88r2.pdf) is a future sanitisation reference. Neither is an implemented capability.

## Distribution review

Record component, commit, archive hash, exact license expression, patches, build recipe, dependencies, notices, source delivery mechanism and reviewer. Check independent invocation, linking, copying and bundling separately. Process separation alone cannot settle license compatibility. Start with parser fixtures. Require a reviewed SBOM and reproducible source bundle where applicable before shipping third-party binaries.

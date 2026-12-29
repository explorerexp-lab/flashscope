# Simulation Guide

FlashScope Desktop includes 12 synthetic storage targets (NVMe SSD, ageing SATA SSD, external HDD, USB 3 flash drive, counterfeit USB drive, microSD, USB-SATA enclosure without SMART, read-only device, corrupted USB drive, shared APFS container, Windows multi-extent volume, and Linux LUKS2 mapping).

## Exploring Safely

1. **Overview & Devices:** Inspect hardware hierarchy (`Connection -> Medium -> Partition -> Container -> Volume -> Mount`) and toggle **Compare Devices** for side-by-side evidence without unverified winners.
2. **Health Monitor:** Switch between **Standard** and **Expert** modes (`e` shortcut) to inspect protocol-specific telemetry (`ATA`, `NVMe`, `SCSI`, or unavailable USB).
3. **Verify:** Protected targets (system disks, shared APFS pools, multi-extent volumes, encrypted mappings, read-only media) refuse S2 write-verification plans. Eligible synthetic targets require a fresh 60-second consent confirmation and reserve at least `max(256 MiB, 5% of free space)`.
4. **Benchmark, Retention, History, Reports:** Inspect simulated `fio` profiles, chunked retention manifests, session history, and redacted v1 JSON reports.

# smartctl Parser Adapter (`FS-010`)

This document describes the offline `smartctl --json` parser under [adapters/smartctl](../../adapters/smartctl/Cargo.toml).

## Design

- **Bitmask exit status (`exit_status.rs`):** Decodes all 8 documented `smartctl(8)` exit bits (`0x01`–`0x80`) simultaneously without collapsing invocation/open failures into health warnings.
- **Protocol separation (`types.rs`, `parser.rs`):** Keeps `AtaTelemetry`, `NvmeTelemetry`, and `ScsiTelemetry` strictly separate. Unknown ATA vendor attribute IDs are preserved raw (`AtaVendorAttribute`) without guessing universal meanings.
- **Precision & honesty:** Parses 64-bit capacities and 128-bit NVMe data units without floating-point loss, never turns missing telemetry into a healthy pass, and never fabricates remaining-life percentages.

## Upstream Reference

- smartmontools (`smartctl(8)`): https://man.archlinux.org/man/smartctl.8.en
- smartmontools repository: https://github.com/smartmontools/smartmontools

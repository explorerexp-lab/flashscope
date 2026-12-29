# fio Benchmark Adapter (`FS-012`)

This document describes the offline `fio` parser and benchmark plan compiler under [adapters/fio](../../adapters/fio/Cargo.toml).

- **JSON / JSON+ parser (`parser.rs`):** Extracts per-job read/write metrics, explicit nanosecond latencies (`slat_ns`, `clat_ns`, `lat_ns`), percentiles (never averaged across jobs), histogram buckets, error codes, configured vs. measured queue depth, and `DirectIo` vs. `Buffered` cache policy. Rejects concatenated multi-document status streams.
- **Interval log parser (`parse_fio_bw_log`):** Parses `bw_log` interval samples separately from cumulative JSON snapshots.
- **Non-executable plans (`profiles.rs`):** Compiles typed `BenchmarkPlan` definitions for all 11 proposed profiles without generating shell strings or raw-device targets.

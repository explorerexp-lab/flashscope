# Benchmark Methodology (`FS-012`)

Upstream reference: https://fio.readthedocs.io/en/latest/fio_doc.html

## Principles

1. **Units:** Always distinguish decimal `MB/s` (`1000^2` B/s) from binary `MiB/s` (`1024^2` B/s), and retain nanosecond latency precision (`slat_ns`, `clat_ns`, `lat_ns`).
2. **Percentiles:** Report `p50`/`p95`/`p99` per job with sample counts; never average percentiles across jobs or runs.
3. **Cache isolation:** Never mix `Buffered` runs into `DirectIo` baselines.
4. **Interval vs. cumulative:** Sustained workloads (e.g., Photography, Video Recording) require 1-second interval bandwidth logs (`bw_log`) so SLC-cache exhaustion and thermal stalls are not hidden by overall averages.
5. **Safety gating:** Read-only profiles (`QuickRead`, `Random4k`, `ArchivalVerification`) operate under `S1` against an existing verified FlashScope test file; write profiles require full `S2` disposable-media authorization.

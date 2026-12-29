# Measurement and interpretation

## Evidence vocabulary

Reported values come from the OS or hardware. Measured values come from a workload. Verified values match a reference. Inferences must name their inputs and alternatives. Unknown fields remain unknown. Always display decimal GB and binary GiB consistently. A marketed 64 GB is about 59.60 GiB before filesystem overhead.

## V01 · Available-space verification

1. Apply [S2](safety.md). Reject unsupported filesystems, shared pools, sparse allocation, compression or deduplication where these undermine coverage. Estimate free space again after creating a bounded plan. Suggested lab reserve is the larger of 256 MiB and 5% of free bytes, rounded up. Refuse if inadequate. Never let an engine fill the host disk.
2. Use a reviewed backend with position-distinct data. For each run, record the method, expected files, lengths and location model on the host. Disclose when a backend's patterns are deterministic across runs. No claim of resistance to deliberately forged responses.
3. Complete writes before reading any payload back. Immediate per-block reads alone can miss wraparound. Request documented flushes, close files, record cache policy and reopen. Offer a separate user-operated safe eject and reconnect verification. Invalidate old consent. Uncertain identity requires resolution before any access.
4. Account for verified, missing, unreadable, mismatching and untested extents. Record displaced patterns separately. Repeated evidence of an earlier range overwritten by a later position supports an alias finding. Random corruption alone cannot establish counterfeit capacity.
5. Report the exact tested scope. Filesystem metadata, pre-existing allocations, reserve and controller spare space remain outside it. Never infer exact physical NAND size from the first bad address.

**Worked example.** A device reports 64,000,000,000 bytes. A 4,294,967,296-byte test passes. Say “4 GiB of test data verified, about 6.7% of reported bytes.” Leave remaining capacity unknown. The ratio describes payload size relative to the OS claim, not physical coverage.

## R01 · Readability

Read only an explicitly approved scope. Record offsets and errors. No known reference means no integrity verdict. Distinguish logical byte offsets from physical NAND locations. Stop on material errors by default. Do not turn retries into an apparent clean pass. For valuable data prioritise preservation.

## B01 · Benchmark proposals

| Profile | Workload | Budget and conditions |
|---|---|---|
| Quick read | Sequential 1 MiB, queue depth 1 | One pass over up to 1 GiB of an approved existing test file |
| Sustained | Sequential 1 MiB, depth 1 | One write pass capped at 8 GiB or 120 s, whichever comes first |
| Small read | Random 4 KiB, depth 1 | Up to 30 s against a verified test file, recorded seed |

These are lab defaults requiring validation. All writes require S2. Never use a random personal file. Record actual queue depth, engine, OS, filesystem, storage path type, connection, test file size, free space, time, bytes, temperature when available and cache mode. If direct I/O fails, report unsupported or obtain a new buffered plan. Avoid silent fallback. A short run may never exhaust cache.

Compute throughput from completed bytes divided by monotonic elapsed time. Label MB/s and MiB/s explicitly. Compute IOPS from completed operations. Store one-second bandwidth windows, sample counts and latency histograms. Show p50/p95/p99 with units and sample count. Never average percentiles. Retain stalls. Compare only matching method versions and compatible conditions. Prefer the median of at least three comparable runs before suggesting a trend. No degradation inference from one unmatched result.

## T01 · Retention

Keep a host-side versioned manifest with random run ID, method, file ordinal, expected length, chunk size (candidate 4 MiB), per-chunk BLAKE3 digest and creation UTC. Hash the ordered manifest metadata and chunk list using an explicitly versioned encoding. Verify the baseline immediately. Disallow absolute paths, traversal and links in imported manifests. Resolve ordinals to application-owned names. An untrusted manifest cannot authorise writes or prove authenticity.

Recheck at user-selected intervals such as 7, 30 and 90 days, read-only. Report actual elapsed time, clock uncertainty, missing files and mismatches separately. Continuous unpowered storage is user-attested. Never extrapolate to future retention. Never silently refresh a failed baseline.

## Recommendations

| Observation | User-facing conclusion |
|---|---|
| Confirmed mismatch | Stop relying on this copy. Preserve accessible data elsewhere |
| Read error | Investigate the drive and connection. Avoid repeated stress |
| Missing data or interrupted run | Coverage incomplete. Show last confirmed scope |
| Missing SMART | Wear unavailable. No negative finding from absence alone |
| Passed scope | Suitable evidence for that tested workload only. Keep independent copies |
| Unexpectedly low throughput | Check connection and conditions before inferring deterioration |

A benchmark cannot override corruption. See [summary precedence](contracts.md).

//! Typed `fio` JSON/JSON+ results, interval logs, and non-executable benchmark plans.

use std::collections::BTreeMap;

/// Cache policy distinction (never mix buffered and direct I/O baselines).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CachePolicy {
    DirectIo,
    Buffered,
    Unknown,
}

/// Workload access pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkloadKind {
    SeqRead,
    SeqWrite,
    RandRead,
    RandWrite,
    MixedReadWrite,
}

/// Latency summary in explicit nanoseconds (`ns`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LatencyNs {
    pub min_ns: Option<u64>,
    pub max_ns: Option<u64>,
    pub mean_ns: Option<u64>,
    pub percentiles_ns: BTreeMap<String, u64>,
}

/// One directional I/O result (`read` or `write`) within a fio job.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FioDirectionMetrics {
    pub io_bytes: u64,
    pub bw_bytes_per_sec: u64,
    pub iops: f64,
    pub total_ios: u64,
    pub runtime_ms: u64,
    pub slat_ns: LatencyNs,
    pub clat_ns: LatencyNs,
    pub lat_ns: LatencyNs,
}

impl FioDirectionMetrics {
    /// Decimal megabytes per second (`1000^2` bytes/s).
    pub fn mb_per_sec(&self) -> f64 {
        self.bw_bytes_per_sec as f64 / 1_000_000.0
    }

    /// Binary mebibytes per second (`1024^2` bytes/s).
    pub fn mib_per_sec(&self) -> f64 {
        self.bw_bytes_per_sec as f64 / 1_048_576.0
    }
}

/// Parsed result for a single `fio` job (percentiles are never averaged across jobs).
#[derive(Clone, Debug, PartialEq)]
pub struct FioJobResult {
    pub jobname: String,
    pub error: i64,
    pub configured_iodepth: Option<u32>,
    pub measured_iodepth_gt0: Option<f64>,
    pub cache_policy: CachePolicy,
    pub read: Option<FioDirectionMetrics>,
    pub write: Option<FioDirectionMetrics>,
    pub latency_buckets_ns: BTreeMap<String, u64>,
    pub latency_buckets_us: BTreeMap<String, u64>,
    pub latency_buckets_ms: BTreeMap<String, u64>,
}

/// Complete parsed `fio --output-format=json` / `json+` snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct FioReport {
    pub fio_version: String,
    pub jobs: Vec<FioJobResult>,
}

/// One interval sample from a `fio` bandwidth log (`bw_log`), distinct from cumulative JSON.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FioIntervalSample {
    pub elapsed_ms: u64,
    pub bw_kib_per_sec: u64,
    pub bw_bytes_per_sec: u64,
    pub direction: u8,
    pub block_size_bytes: u64,
    pub offset_bytes: Option<u64>,
}

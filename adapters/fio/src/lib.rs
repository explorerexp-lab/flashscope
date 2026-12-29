//! Offline `fio` JSON/JSON+ parser and non-executable benchmark plan compiler (`FS-012`).
//! Never executes `fio` and never generates raw-device targets or shell strings.

pub mod parser;
pub mod profiles;
pub mod types;

pub use parser::{FioParseError, parse_fio_bw_log, parse_fio_json};
pub use profiles::{
    BenchmarkPlan, BenchmarkProfileId, BenchmarkSafetyClass, build_benchmark_plan,
};
pub use types::{
    CachePolicy, FioDirectionMetrics, FioIntervalSample, FioJobResult, FioReport, LatencyNs,
    WorkloadKind,
};

//! Typed, non-executable benchmark plans for FlashScope's 11 proposed profiles.
//! Produces structured parameters only; never generates raw-device targets or shell strings.

use crate::types::{CachePolicy, WorkloadKind};

/// Safety class for a benchmark profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchmarkSafetyClass {
    /// Read-only against an approved existing FlashScope test file.
    S1,
    /// Write workload requiring full S2 disposable-media authorization.
    S2,
}

/// Enumerated benchmark profile identifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchmarkProfileId {
    QuickRead,
    StandardSequential,
    SustainedSequential,
    Random4k,
    SmallFiles,
    PortableOs,
    RaspberryPiStorage,
    Photography,
    VideoRecording,
    DeveloperWorkloads,
    ArchivalVerification,
}

/// Typed, non-executable benchmark plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchmarkPlan {
    pub id: BenchmarkProfileId,
    pub workload_type: WorkloadKind,
    pub transfer_size_bytes: u64,
    pub block_size_bytes: u64,
    pub queue_depth: u32,
    pub duration_limit_secs: u64,
    pub max_byte_budget: u64,
    pub cache_policy: CachePolicy,
    pub safety_class: BenchmarkSafetyClass,
    pub required_capabilities: &'static [&'static str],
    pub interpretation_limitations: &'static str,
}

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * 1024 * 1024;

/// Compile a typed, non-executable benchmark plan for a given profile.
pub fn build_benchmark_plan(profile: BenchmarkProfileId) -> BenchmarkPlan {
    match profile {
        BenchmarkProfileId::QuickRead => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::SeqRead,
            transfer_size_bytes: GIB,
            block_size_bytes: MIB,
            queue_depth: 1,
            duration_limit_secs: 60,
            max_byte_budget: 0,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S1,
            required_capabilities: &[
                "existing_verified_test_file",
                "direct_io_or_explicit_buffered",
            ],
            interpretation_limitations: "Measures sequential read over up to 1 GiB of an existing test file only.",
        },
        BenchmarkProfileId::StandardSequential => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::MixedReadWrite,
            transfer_size_bytes: 2 * GIB,
            block_size_bytes: MIB,
            queue_depth: 1,
            duration_limit_secs: 90,
            max_byte_budget: 2 * GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target", "reserve_headroom"],
            interpretation_limitations: "Short sequential pass may not exhaust large SLC write caches.",
        },
        BenchmarkProfileId::SustainedSequential => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::SeqWrite,
            transfer_size_bytes: 8 * GIB,
            block_size_bytes: MIB,
            queue_depth: 1,
            duration_limit_secs: 120,
            max_byte_budget: 8 * GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &[
                "s2_disposable_target",
                "reserve_headroom",
                "interval_bw_log",
            ],
            interpretation_limitations: "Capped at 8 GiB or 120 s; thermal throttling depends on ambient airflow.",
        },
        BenchmarkProfileId::Random4k => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::RandRead,
            transfer_size_bytes: 512 * MIB,
            block_size_bytes: 4096,
            queue_depth: 1,
            duration_limit_secs: 30,
            max_byte_budget: 0,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S1,
            required_capabilities: &["existing_verified_test_file"],
            interpretation_limitations: "QD1 4 KiB random read reflects single-thread latency, not multi-queue peak IOPS.",
        },
        BenchmarkProfileId::SmallFiles => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::MixedReadWrite,
            transfer_size_bytes: 256 * MIB,
            block_size_bytes: 16 * 1024,
            queue_depth: 4,
            duration_limit_secs: 60,
            max_byte_budget: 256 * MIB,
            cache_policy: CachePolicy::Buffered,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target", "explicit_buffered_plan"],
            interpretation_limitations: "Buffered metadata-heavy profile; cannot enter direct-I/O trend baselines.",
        },
        BenchmarkProfileId::PortableOs => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::MixedReadWrite,
            transfer_size_bytes: 4 * GIB,
            block_size_bytes: 4096,
            queue_depth: 4,
            duration_limit_secs: 120,
            max_byte_budget: 4 * GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target", "usb3_or_thunderbolt"],
            interpretation_limitations: "Models mixed OS paging; USB bridge UASP vs BOT strongly affects QD4 results.",
        },
        BenchmarkProfileId::RaspberryPiStorage => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::MixedReadWrite,
            transfer_size_bytes: GIB,
            block_size_bytes: 4096,
            queue_depth: 1,
            duration_limit_secs: 90,
            max_byte_budget: GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target"],
            interpretation_limitations: "Card-reader bus speed may cap sequential throughput below native SD UHS ratings.",
        },
        BenchmarkProfileId::Photography => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::SeqWrite,
            transfer_size_bytes: 4 * GIB,
            block_size_bytes: MIB,
            queue_depth: 1,
            duration_limit_secs: 90,
            max_byte_budget: 4 * GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target", "interval_bw_log"],
            interpretation_limitations: "Burst camera buffers depend on minimum 1-second sustained write windows, not average speed.",
        },
        BenchmarkProfileId::VideoRecording => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::SeqWrite,
            transfer_size_bytes: 8 * GIB,
            block_size_bytes: 4 * MIB,
            queue_depth: 1,
            duration_limit_secs: 120,
            max_byte_budget: 8 * GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target", "interval_bw_log"],
            interpretation_limitations: "Any 1-second stall below target bitrate can drop frames even if mean throughput passes.",
        },
        BenchmarkProfileId::DeveloperWorkloads => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::MixedReadWrite,
            transfer_size_bytes: 2 * GIB,
            block_size_bytes: 32 * 1024,
            queue_depth: 4,
            duration_limit_secs: 90,
            max_byte_budget: 2 * GIB,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S2,
            required_capabilities: &["s2_disposable_target"],
            interpretation_limitations: "Does not model host OS page-cache hits during repeated incremental builds.",
        },
        BenchmarkProfileId::ArchivalVerification => BenchmarkPlan {
            id: profile,
            workload_type: WorkloadKind::SeqRead,
            transfer_size_bytes: 4 * GIB,
            block_size_bytes: MIB,
            queue_depth: 1,
            duration_limit_secs: 120,
            max_byte_budget: 0,
            cache_policy: CachePolicy::DirectIo,
            safety_class: BenchmarkSafetyClass::S1,
            required_capabilities: &["existing_verified_test_file"],
            interpretation_limitations: "Read throughput does not verify cryptographic retention integrity.",
        },
    }
}

//! Deterministic offline tests for `flashscope-adapter-fio` (`FS-012`).
//! Never executes `fio` or performs live benchmarking.

use flashscope_adapter_fio::{
    BenchmarkProfileId, BenchmarkSafetyClass, CachePolicy, FioParseError, WorkloadKind,
    build_benchmark_plan, parse_fio_bw_log, parse_fio_json,
};

const FIO_SEQ_READ_JSON: &str = r#"{
  "fio version": "fio-3.36",
  "jobs": [
    {
      "jobname": "quick_read",
      "error": 0,
      "job options": { "iodepth": "1", "direct": "1" },
      "iodepth_level": { "1": 100.0 },
      "read": {
        "io_bytes": 1073741824,
        "bw_bytes": 104857600,
        "iops": 100.0,
        "total_ios": 1024,
        "runtime": 10240,
        "slat_ns": { "min": 1000, "max": 50000, "mean": 4500.0 },
        "clat_ns": {
          "min": 500000,
          "max": 25000000,
          "mean": 9900000.0,
          "percentile": {
            "50.000000": 9500000,
            "95.000000": 14000000,
            "99.000000": 21000000
          }
        },
        "lat_ns": { "min": 501000, "max": 25050000, "mean": 9904500.0 }
      },
      "write": { "io_bytes": 0, "bw_bytes": 0, "iops": 0.0, "total_ios": 0, "runtime": 0 },
      "latency_ns": { "1000": 12 },
      "latency_us": { "500": 100 },
      "latency_ms": { "10": 912 }
    }
  ]
}"#;

#[test]
fn t01_seq_read_and_mb_vs_mib_distinction() {
    let r = parse_fio_json(FIO_SEQ_READ_JSON).unwrap();
    assert_eq!(r.fio_version, "fio-3.36");
    let job = &r.jobs[0];
    assert_eq!(job.cache_policy, CachePolicy::DirectIo);
    let read = job.read.as_ref().unwrap();
    assert_eq!(read.bw_bytes_per_sec, 104_857_600);
    assert!((read.mib_per_sec() - 100.0).abs() < 1e-6);
    assert!((read.mb_per_sec() - 104.8576).abs() < 1e-6);
    assert!(job.write.is_none());
}

#[test]
fn t02_seq_write_parsed() {
    let json = r#"{
      "fio version": "fio-3.36",
      "jobs": [{
        "jobname": "seq_write",
        "error": 0,
        "job options": { "iodepth": "1", "direct": "0" },
        "read": { "io_bytes": 0, "bw_bytes": 0, "total_ios": 0, "runtime": 0 },
        "write": { "io_bytes": 2147483648, "bw_bytes": 52428800, "iops": 50.0, "total_ios": 2048, "runtime": 40960 }
      }]
    }"#;
    let r = parse_fio_json(json).unwrap();
    assert_eq!(r.jobs[0].cache_policy, CachePolicy::Buffered);
    assert!(r.jobs[0].read.is_none());
    assert_eq!(r.jobs[0].write.as_ref().unwrap().io_bytes, 2_147_483_648);
}

#[test]
fn t03_rand_read_percentiles_and_ns_units() {
    let r = parse_fio_json(FIO_SEQ_READ_JSON).unwrap();
    let clat = &r.jobs[0].read.as_ref().unwrap().clat_ns;
    assert_eq!(clat.percentiles_ns.get("50.000000"), Some(&9_500_000));
    assert_eq!(clat.percentiles_ns.get("95.000000"), Some(&14_000_000));
    assert_eq!(clat.percentiles_ns.get("99.000000"), Some(&21_000_000));
}

#[test]
fn t04_rand_write_and_bw_fallback_from_kib() {
    let json = r#"{
      "fio version": "fio-3.35",
      "jobs": [{
        "jobname": "rand_write_4k",
        "error": 0,
        "write": { "io_bytes": 4096000, "bw": 1000, "iops": 250.0, "total_ios": 1000, "runtime": 4000 }
      }]
    }"#;
    let r = parse_fio_json(json).unwrap();
    assert_eq!(
        r.jobs[0].write.as_ref().unwrap().bw_bytes_per_sec,
        1_024_000
    );
}

#[test]
fn t05_mixed_read_write_workload_preserves_both_directions() {
    let json = r#"{
      "fio version": "fio-3.36",
      "jobs": [{
        "jobname": "mixed",
        "error": 0,
        "read": { "io_bytes": 1048576, "bw_bytes": 1048576, "iops": 256.0, "total_ios": 256, "runtime": 1000 },
        "write": { "io_bytes": 524288, "bw_bytes": 524288, "iops": 128.0, "total_ios": 128, "runtime": 1000 }
      }]
    }"#;
    let r = parse_fio_json(json).unwrap();
    assert!(r.jobs[0].read.is_some());
    assert!(r.jobs[0].write.is_some());
}

#[test]
fn t06_histogram_buckets_ns_us_ms_preserved() {
    let r = parse_fio_json(FIO_SEQ_READ_JSON).unwrap();
    assert_eq!(r.jobs[0].latency_buckets_ns.get("1000"), Some(&12));
    assert_eq!(r.jobs[0].latency_buckets_us.get("500"), Some(&100));
    assert_eq!(r.jobs[0].latency_buckets_ms.get("10"), Some(&912));
}

#[test]
fn t07_submission_completion_and_total_latencies_distinct() {
    let r = parse_fio_json(FIO_SEQ_READ_JSON).unwrap();
    let read = r.jobs[0].read.as_ref().unwrap();
    assert_eq!(read.slat_ns.min_ns, Some(1000));
    assert_eq!(read.clat_ns.min_ns, Some(500_000));
    assert_eq!(read.lat_ns.min_ns, Some(501_000));
}

#[test]
fn t08_device_error_code_preserved() {
    let json = FIO_SEQ_READ_JSON.replace(r#""error": 0"#, r#""error": 5"#);
    let r = parse_fio_json(&json).unwrap();
    assert_eq!(r.jobs[0].error, 5);
}

#[test]
fn t09_multiple_jobs_kept_separate_never_averaged() {
    let json = r#"{
      "fio version": "fio-3.36",
      "jobs": [
        { "jobname": "j1", "error": 0, "read": { "io_bytes": 100, "bw_bytes": 100, "total_ios": 1, "runtime": 1000, "clat_ns": { "percentile": { "99.000000": 1000 } } } },
        { "jobname": "j2", "error": 0, "read": { "io_bytes": 100, "bw_bytes": 100, "total_ios": 1, "runtime": 1000, "clat_ns": { "percentile": { "99.000000": 9000 } } } }
      ]
    }"#;
    let r = parse_fio_json(json).unwrap();
    assert_eq!(r.jobs.len(), 2);
    assert_eq!(
        r.jobs[0].read.as_ref().unwrap().clat_ns.percentiles_ns["99.000000"],
        1000
    );
    assert_eq!(
        r.jobs[1].read.as_ref().unwrap().clat_ns.percentiles_ns["99.000000"],
        9000
    );
}

#[test]
fn t10_concatenated_status_json_rejected() {
    let concat = format!("{FIO_SEQ_READ_JSON}\n{FIO_SEQ_READ_JSON}");
    assert!(matches!(
        parse_fio_json(&concat),
        Err(FioParseError::InvalidJson(_))
    ));
}

#[test]
fn t11_truncated_json_rejected() {
    assert!(matches!(
        parse_fio_json("{ \"fio version\": \"fio-3.36\""),
        Err(FioParseError::InvalidJson(_))
    ));
}

#[test]
fn t12_missing_fio_version_rejected() {
    assert_eq!(
        parse_fio_json(r#"{ "jobs": [] }"#),
        Err(FioParseError::MissingField("fio version"))
    );
}

#[test]
fn t13_missing_jobs_array_rejected() {
    assert_eq!(
        parse_fio_json(r#"{ "fio version": "fio-3.36" }"#),
        Err(FioParseError::MissingField("jobs"))
    );
}

#[test]
fn t14_missing_jobname_rejected() {
    assert_eq!(
        parse_fio_json(r#"{ "fio version": "fio-3.36", "jobs": [{}] }"#),
        Err(FioParseError::MissingField("jobs[].jobname"))
    );
}

#[test]
fn t15_interval_bw_log_parsed_separately() {
    let log = "1000, 51200, 1, 1048576, 0\n2000, 48000, 1, 1048576, 52428800\n";
    let samples = parse_fio_bw_log(log).unwrap();
    assert_eq!(samples.len(), 2);
    assert_eq!(samples[0].elapsed_ms, 1000);
    assert_eq!(samples[0].bw_kib_per_sec, 51200);
    assert_eq!(samples[0].bw_bytes_per_sec, 51200 * 1024);
    assert_eq!(samples[1].offset_bytes, Some(52_428_800));
}

#[test]
fn t16_interval_bw_log_without_offset_column() {
    let samples = parse_fio_bw_log("1000, 1024, 0, 4096\n").unwrap();
    assert_eq!(samples[0].offset_bytes, None);
    assert_eq!(samples[0].direction, 0);
}

#[test]
fn t17_malformed_interval_bw_log_rejected() {
    assert_eq!(
        parse_fio_bw_log("1000, bad, 0, 4096\n"),
        Err(FioParseError::MalformedIntervalLine(1))
    );
    assert_eq!(
        parse_fio_bw_log("1000, 1024\n"),
        Err(FioParseError::MalformedIntervalLine(1))
    );
}

#[test]
fn t18_interval_bw_overflow_rejected() {
    assert_eq!(
        parse_fio_bw_log(&format!("1000, {}, 0, 4096\n", u64::MAX)),
        Err(FioParseError::ArithmeticOverflow)
    );
}

#[test]
fn t19_configured_vs_measured_iodepth_preserved() {
    let r = parse_fio_json(FIO_SEQ_READ_JSON).unwrap();
    assert_eq!(r.jobs[0].configured_iodepth, Some(1));
    assert_eq!(r.jobs[0].measured_iodepth_gt0, Some(100.0));
}

#[test]
fn t20_unknown_cache_policy_when_direct_option_absent() {
    let json = r#"{ "fio version": "fio-3.36", "jobs": [{ "jobname": "x" }] }"#;
    let r = parse_fio_json(json).unwrap();
    assert_eq!(r.jobs[0].cache_policy, CachePolicy::Unknown);
}

#[test]
fn t21_all_11_profiles_compile_valid_non_executable_plans() {
    let all = [
        BenchmarkProfileId::QuickRead,
        BenchmarkProfileId::StandardSequential,
        BenchmarkProfileId::SustainedSequential,
        BenchmarkProfileId::Random4k,
        BenchmarkProfileId::SmallFiles,
        BenchmarkProfileId::PortableOs,
        BenchmarkProfileId::RaspberryPiStorage,
        BenchmarkProfileId::Photography,
        BenchmarkProfileId::VideoRecording,
        BenchmarkProfileId::DeveloperWorkloads,
        BenchmarkProfileId::ArchivalVerification,
    ];
    for id in all {
        let plan = build_benchmark_plan(id);
        assert!(plan.block_size_bytes > 0);
        assert!(plan.transfer_size_bytes > 0);
        assert!(plan.duration_limit_secs > 0);
        assert!(!plan.required_capabilities.is_empty());
        assert!(!plan.interpretation_limitations.is_empty());
    }
}

#[test]
fn t22_read_only_profiles_are_s1_with_zero_write_budget() {
    for id in [
        BenchmarkProfileId::QuickRead,
        BenchmarkProfileId::Random4k,
        BenchmarkProfileId::ArchivalVerification,
    ] {
        let p = build_benchmark_plan(id);
        assert_eq!(p.safety_class, BenchmarkSafetyClass::S1);
        assert_eq!(p.max_byte_budget, 0);
    }
}

#[test]
fn t23_write_profiles_require_s2_and_nonzero_budget() {
    for id in [
        BenchmarkProfileId::StandardSequential,
        BenchmarkProfileId::SustainedSequential,
        BenchmarkProfileId::SmallFiles,
        BenchmarkProfileId::PortableOs,
        BenchmarkProfileId::RaspberryPiStorage,
        BenchmarkProfileId::Photography,
        BenchmarkProfileId::VideoRecording,
        BenchmarkProfileId::DeveloperWorkloads,
    ] {
        let p = build_benchmark_plan(id);
        assert_eq!(p.safety_class, BenchmarkSafetyClass::S2);
        assert!(p.max_byte_budget > 0);
        assert!(p.max_byte_budget <= p.transfer_size_bytes);
    }
}

#[test]
fn t24_sustained_sequential_matches_methods_v01_b01_cap() {
    let p = build_benchmark_plan(BenchmarkProfileId::SustainedSequential);
    assert_eq!(p.workload_type, WorkloadKind::SeqWrite);
    assert_eq!(p.max_byte_budget, 8 * 1024 * 1024 * 1024);
    assert_eq!(p.duration_limit_secs, 120);
    assert_eq!(p.queue_depth, 1);
}

#[test]
fn t25_small_files_explicitly_buffered() {
    let p = build_benchmark_plan(BenchmarkProfileId::SmallFiles);
    assert_eq!(p.cache_policy, CachePolicy::Buffered);
}

#[test]
fn t26_photography_and_video_require_interval_bw_log() {
    for id in [
        BenchmarkProfileId::Photography,
        BenchmarkProfileId::VideoRecording,
    ] {
        let p = build_benchmark_plan(id);
        assert!(p.required_capabilities.contains(&"interval_bw_log"));
    }
}

#[test]
fn t27_random_4k_matches_b01_30s_budget() {
    let p = build_benchmark_plan(BenchmarkProfileId::Random4k);
    assert_eq!(p.block_size_bytes, 4096);
    assert_eq!(p.duration_limit_secs, 30);
    assert_eq!(p.queue_depth, 1);
}

#[test]
fn t28_portable_os_and_rpi_use_4k_block_size() {
    assert_eq!(
        build_benchmark_plan(BenchmarkProfileId::PortableOs).block_size_bytes,
        4096
    );
    assert_eq!(
        build_benchmark_plan(BenchmarkProfileId::RaspberryPiStorage).block_size_bytes,
        4096
    );
}

#[test]
fn t29_runtime_ms_and_total_ios_preserved() {
    let r = parse_fio_json(FIO_SEQ_READ_JSON).unwrap();
    let read = r.jobs[0].read.as_ref().unwrap();
    assert_eq!(read.runtime_ms, 10240);
    assert_eq!(read.total_ios, 1024);
}

#[test]
fn t30_empty_bw_log_yields_empty_vec() {
    assert!(parse_fio_bw_log("\n  \n").unwrap().is_empty());
}

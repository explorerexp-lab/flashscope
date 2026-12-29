//! Offline `fio` JSON/JSON+ and interval bandwidth log parsers.

use crate::types::{
    CachePolicy, FioDirectionMetrics, FioIntervalSample, FioJobResult, FioReport, LatencyNs,
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Errors returned when `fio` output is malformed, truncated, or concatenated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FioParseError {
    InvalidJson(String),
    MissingField(&'static str),
    MalformedIntervalLine(usize),
    ArithmeticOverflow,
}

fn parse_latency(obj: Option<&Value>) -> LatencyNs {
    let Some(v) = obj else {
        return LatencyNs::default();
    };
    let mut percentiles = BTreeMap::new();
    if let Some(pmap) = v.get("percentile").and_then(Value::as_object) {
        for (k, val) in pmap {
            if let Some(ns) = val.as_u64() {
                percentiles.insert(k.clone(), ns);
            }
        }
    }
    LatencyNs {
        min_ns: v.get("min").and_then(Value::as_u64),
        max_ns: v.get("max").and_then(Value::as_u64),
        mean_ns: v.get("mean").and_then(Value::as_f64).map(|f| f as u64),
        percentiles_ns: percentiles,
    }
}

fn parse_direction(obj: Option<&Value>) -> Option<FioDirectionMetrics> {
    let v = obj?;
    let io_bytes = v.get("io_bytes").and_then(Value::as_u64).unwrap_or(0);
    let total_ios = v.get("total_ios").and_then(Value::as_u64).unwrap_or(0);
    let bw_bytes_per_sec = v
        .get("bw_bytes")
        .and_then(Value::as_u64)
        .or_else(|| {
            v.get("bw")
                .and_then(Value::as_u64)
                .and_then(|kib| kib.checked_mul(1024))
        })
        .unwrap_or(0);
    let iops = v.get("iops").and_then(Value::as_f64).unwrap_or(0.0);
    let runtime_ms = v.get("runtime").and_then(Value::as_u64).unwrap_or(0);

    if io_bytes == 0 && total_ios == 0 && bw_bytes_per_sec == 0 && runtime_ms == 0 {
        return None;
    }

    Some(FioDirectionMetrics {
        io_bytes,
        bw_bytes_per_sec,
        iops,
        total_ios,
        runtime_ms,
        slat_ns: parse_latency(v.get("slat_ns")),
        clat_ns: parse_latency(v.get("clat_ns")),
        lat_ns: parse_latency(v.get("lat_ns")),
    })
}

fn parse_buckets(obj: Option<&Value>) -> BTreeMap<String, u64> {
    let mut map = BTreeMap::new();
    if let Some(o) = obj.and_then(Value::as_object) {
        for (k, v) in o {
            if let Some(count) = v.as_u64() {
                map.insert(k.clone(), count);
            }
        }
    }
    map
}

/// Parse a single `fio --output-format=json` or `json+` document.
/// Rejects concatenated multi-document status streams.
pub fn parse_fio_json(json_text: &str) -> Result<FioReport, FioParseError> {
    let root: Value =
        serde_json::from_str(json_text).map_err(|e| FioParseError::InvalidJson(e.to_string()))?;
    let fio_version = root
        .get("fio version")
        .and_then(Value::as_str)
        .ok_or(FioParseError::MissingField("fio version"))?
        .to_string();
    let jobs_arr = root
        .get("jobs")
        .and_then(Value::as_array)
        .ok_or(FioParseError::MissingField("jobs"))?;

    let mut jobs = Vec::with_capacity(jobs_arr.len());
    for job in jobs_arr {
        let jobname = job
            .get("jobname")
            .and_then(Value::as_str)
            .ok_or(FioParseError::MissingField("jobs[].jobname"))?
            .to_string();
        let error = job.get("error").and_then(Value::as_i64).unwrap_or(0);
        let opts = job.get("job options");
        let configured_iodepth = opts
            .and_then(|o| o.get("iodepth"))
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<u32>().ok());
        let cache_policy = match opts.and_then(|o| o.get("direct")).and_then(Value::as_str) {
            Some("1") => CachePolicy::DirectIo,
            Some("0") => CachePolicy::Buffered,
            _ => CachePolicy::Unknown,
        };
        let measured_iodepth_gt0 = job
            .get("iodepth_level")
            .and_then(|m| m.get(">=64").or_else(|| m.get("1")))
            .and_then(Value::as_f64);

        jobs.push(FioJobResult {
            jobname,
            error,
            configured_iodepth,
            measured_iodepth_gt0,
            cache_policy,
            read: parse_direction(job.get("read")),
            write: parse_direction(job.get("write")),
            latency_buckets_ns: parse_buckets(job.get("latency_ns")),
            latency_buckets_us: parse_buckets(job.get("latency_us")),
            latency_buckets_ms: parse_buckets(job.get("latency_ms")),
        });
    }

    Ok(FioReport { fio_version, jobs })
}

/// Parse `fio` interval bandwidth log (`time_ms, bw_kib, ddir, bs[, offset]`).
pub fn parse_fio_bw_log(text: &str) -> Result<Vec<FioIntervalSample>, FioParseError> {
    let mut samples = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let cols: Vec<&str> = t.split(',').map(str::trim).collect();
        if cols.len() < 4 {
            return Err(FioParseError::MalformedIntervalLine(idx + 1));
        }
        let elapsed_ms = cols[0]
            .parse::<u64>()
            .map_err(|_| FioParseError::MalformedIntervalLine(idx + 1))?;
        let bw_kib_per_sec = cols[1]
            .parse::<u64>()
            .map_err(|_| FioParseError::MalformedIntervalLine(idx + 1))?;
        let bw_bytes_per_sec = bw_kib_per_sec
            .checked_mul(1024)
            .ok_or(FioParseError::ArithmeticOverflow)?;
        let direction = cols[2]
            .parse::<u8>()
            .map_err(|_| FioParseError::MalformedIntervalLine(idx + 1))?;
        let block_size_bytes = cols[3]
            .parse::<u64>()
            .map_err(|_| FioParseError::MalformedIntervalLine(idx + 1))?;
        let offset_bytes = if cols.len() >= 5 {
            Some(
                cols[4]
                    .parse::<u64>()
                    .map_err(|_| FioParseError::MalformedIntervalLine(idx + 1))?,
            )
        } else {
            None
        };
        samples.push(FioIntervalSample {
            elapsed_ms,
            bw_kib_per_sec,
            bw_bytes_per_sec,
            direction,
            block_size_bytes,
            offset_bytes,
        });
    }
    Ok(samples)
}

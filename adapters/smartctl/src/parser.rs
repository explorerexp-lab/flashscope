//! Offline `smartctl --json` parser.

use crate::exit_status::ExitStatusFlags;
use crate::types::{
    AtaTelemetry, AtaVendorAttribute, ErrorLogRecord, NvmeTelemetry, ProtocolKind,
    ProtocolTelemetry, RawMetric, ScsiTelemetry, SelfTestRecord, SmartReport, TelemetryOutcome,
};
use serde_json::Value;

/// Errors returned when `smartctl` JSON is malformed or has an unsupported format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmartParseError {
    InvalidJson(String),
    MissingFormatVersion,
    UnsupportedFormatVersion(Vec<u64>),
    IntegerPrecisionOrType(&'static str),
}

fn parse_u64_exact(v: &Value, field: &'static str) -> Result<Option<u64>, SmartParseError> {
    if v.is_null() {
        return Ok(None);
    }
    if let Some(n) = v.as_u64() {
        return Ok(Some(n));
    }
    if let Some(s) = v.as_str() {
        let parsed = s
            .trim()
            .parse::<u64>()
            .map_err(|_| SmartParseError::IntegerPrecisionOrType(field))?;
        return Ok(Some(parsed));
    }
    Err(SmartParseError::IntegerPrecisionOrType(field))
}

fn parse_u128_exact(v: &Value, field: &'static str) -> Result<Option<u128>, SmartParseError> {
    if v.is_null() {
        return Ok(None);
    }
    if let Some(n) = v.as_u64() {
        return Ok(Some(u128::from(n)));
    }
    if let Some(s) = v.as_str() {
        let parsed = s
            .trim()
            .parse::<u128>()
            .map_err(|_| SmartParseError::IntegerPrecisionOrType(field))?;
        return Ok(Some(parsed));
    }
    Err(SmartParseError::IntegerPrecisionOrType(field))
}

fn classify_messages_outcome(
    messages: &[String],
    exit_flags: &ExitStatusFlags,
    has_telemetry: bool,
) -> TelemetryOutcome {
    let joined = messages.join(" ").to_ascii_lowercase();
    if joined.contains("permission denied") || joined.contains("operation not permitted") {
        return TelemetryOutcome::PermissionDenied;
    }
    if joined.contains("unknown usb bridge") || joined.contains("please specify device type") {
        return TelemetryOutcome::UnsupportedBridge;
    }
    if joined.contains("smart support is: unavailable")
        || joined.contains("smart support is: disabled")
    {
        return TelemetryOutcome::Unavailable;
    }
    if exit_flags.device_open_failed || exit_flags.smart_command_failed {
        if has_telemetry {
            return TelemetryOutcome::Partial;
        }
        return TelemetryOutcome::CommunicationFailure;
    }
    if has_telemetry {
        if exit_flags.has_invocation_or_io_error() {
            TelemetryOutcome::Partial
        } else {
            TelemetryOutcome::Available
        }
    } else {
        TelemetryOutcome::Unavailable
    }
}

/// Parse a `smartctl --json` document paired with the process exit code.
pub fn parse_smartctl_json(
    json_text: &str,
    exit_code: i32,
) -> Result<SmartReport, SmartParseError> {
    let root: Value =
        serde_json::from_str(json_text).map_err(|e| SmartParseError::InvalidJson(e.to_string()))?;
    let exit_flags = ExitStatusFlags::from_exit_code(exit_code);

    let version_arr = root
        .get("json_format_version")
        .and_then(Value::as_array)
        .ok_or(SmartParseError::MissingFormatVersion)?;
    let mut json_format_version = Vec::with_capacity(version_arr.len());
    for item in version_arr {
        let num = item.as_u64().ok_or(SmartParseError::MissingFormatVersion)?;
        json_format_version.push(num);
    }
    if json_format_version.first().copied() != Some(1) {
        return Err(SmartParseError::UnsupportedFormatVersion(
            json_format_version,
        ));
    }

    let mut messages = Vec::new();
    if let Some(msgs) = root
        .get("smartctl")
        .and_then(|s| s.get("messages"))
        .and_then(Value::as_array)
    {
        for m in msgs {
            if let Some(txt) = m.get("string").and_then(Value::as_str) {
                messages.push(txt.to_string());
            }
        }
    }

    let model_name = root
        .get("model_name")
        .and_then(Value::as_str)
        .map(str::to_string);
    let firmware_version = root
        .get("firmware_version")
        .and_then(Value::as_str)
        .map(str::to_string);
    let capacity_bytes = match root.get("user_capacity").and_then(|u| u.get("bytes")) {
        Some(v) => parse_u64_exact(v, "user_capacity.bytes")?,
        None => None,
    };
    let rotation_rate_rpm = match root.get("rotation_rate") {
        Some(v) => parse_u64_exact(v, "rotation_rate")?,
        None => None,
    };
    let smart_passed = root
        .get("smart_status")
        .and_then(|s| s.get("passed"))
        .and_then(Value::as_bool);

    let proto_str = root
        .get("device")
        .and_then(|d| d.get("protocol"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let protocol = match proto_str.to_ascii_lowercase().as_str() {
        "ata" => ProtocolKind::Ata,
        "nvme" => ProtocolKind::Nvme,
        "scsi" => ProtocolKind::Scsi,
        _ => {
            if root.get("nvme_smart_health_information_log").is_some() {
                ProtocolKind::Nvme
            } else if root.get("ata_smart_attributes").is_some() {
                ProtocolKind::Ata
            } else if root.get("scsi_grown_defect_list").is_some() {
                ProtocolKind::Scsi
            } else {
                ProtocolKind::Unknown
            }
        }
    };

    let mut self_tests = Vec::new();
    let mut error_logs = Vec::new();

    let telemetry = match protocol {
        ProtocolKind::Ata => {
            let ata = parse_ata(&root, &mut self_tests, &mut error_logs)?;
            ProtocolTelemetry::Ata(ata)
        }
        ProtocolKind::Nvme => {
            let nvme = parse_nvme(&root, &mut self_tests, &mut error_logs)?;
            ProtocolTelemetry::Nvme(nvme)
        }
        ProtocolKind::Scsi => {
            let scsi = parse_scsi(&root, &mut self_tests)?;
            ProtocolTelemetry::Scsi(scsi)
        }
        ProtocolKind::Unknown => ProtocolTelemetry::None,
    };

    let has_telemetry = !matches!(telemetry, ProtocolTelemetry::None) || smart_passed.is_some();
    let outcome = classify_messages_outcome(&messages, &exit_flags, has_telemetry);

    Ok(SmartReport {
        json_format_version,
        exit_flags,
        outcome,
        protocol,
        model_name,
        firmware_version,
        capacity_bytes,
        rotation_rate_rpm,
        smart_passed,
        telemetry,
        self_tests,
        error_logs,
        messages,
    })
}

fn parse_ata(
    root: &Value,
    self_tests: &mut Vec<SelfTestRecord>,
    error_logs: &mut Vec<ErrorLogRecord>,
) -> Result<AtaTelemetry, SmartParseError> {
    let mut ata = AtaTelemetry::default();
    if let Some(temp) = root
        .get("temperature")
        .and_then(|t| t.get("current"))
        .and_then(Value::as_i64)
    {
        ata.temperature_celsius = Some(temp);
    }
    if let Some(poh) = root
        .get("power_on_time")
        .and_then(|p| p.get("hours"))
        .and_then(Value::as_u64)
    {
        ata.power_on_hours = Some(RawMetric {
            value: u128::from(poh),
            unit: "hours",
        });
    }
    if let Some(pc) = root.get("power_cycle_count").and_then(Value::as_u64) {
        ata.power_cycles = Some(RawMetric {
            value: u128::from(pc),
            unit: "cycles",
        });
    }

    if let Some(table) = root
        .get("ata_smart_attributes")
        .and_then(|a| a.get("table"))
        .and_then(Value::as_array)
    {
        for row in table {
            let id = row.get("id").and_then(Value::as_u64).unwrap_or(0);
            let name = row
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Unknown_Attribute")
                .to_string();
            let value = row.get("value").and_then(Value::as_u64);
            let worst = row.get("worst").and_then(Value::as_u64);
            let thresh = row.get("thresh").and_then(Value::as_u64);
            let when_failed = row
                .get("when_failed")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            let raw_value = match row.get("raw").and_then(|r| r.get("value")) {
                Some(v) => parse_u64_exact(v, "ata_smart_attributes.raw.value")?,
                None => None,
            };
            let raw_string = row
                .get("raw")
                .and_then(|r| r.get("string"))
                .and_then(Value::as_str)
                .map(str::to_string);

            // Standard well-known ATA attribute IDs only; unknown IDs remain uninterpreted.
            match (id, raw_value) {
                (5, Some(v)) => {
                    ata.reallocated_sectors = Some(RawMetric {
                        value: u128::from(v),
                        unit: "sectors",
                    })
                }
                (197, Some(v)) => {
                    ata.pending_sectors = Some(RawMetric {
                        value: u128::from(v),
                        unit: "sectors",
                    })
                }
                (198, Some(v)) => {
                    ata.uncorrectable_sectors = Some(RawMetric {
                        value: u128::from(v),
                        unit: "sectors",
                    })
                }
                (199, Some(v)) => {
                    ata.interface_crc_errors = Some(RawMetric {
                        value: u128::from(v),
                        unit: "errors",
                    })
                }
                _ => {}
            }

            ata.vendor_attributes.push(AtaVendorAttribute {
                id,
                name,
                value,
                worst,
                thresh,
                when_failed,
                raw_value,
                raw_string,
            });
        }
    }

    if let Some(tests) = root
        .get("ata_smart_self_test_log")
        .and_then(|l| l.get("standard"))
        .and_then(|s| s.get("table"))
        .and_then(Value::as_array)
    {
        for t in tests {
            self_tests.push(SelfTestRecord {
                description: t
                    .get("type")
                    .and_then(|x| x.get("string"))
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
                status: t
                    .get("status")
                    .and_then(|x| x.get("string"))
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
                passed: t
                    .get("status")
                    .and_then(|x| x.get("passed"))
                    .and_then(Value::as_bool),
                lifetime_hours: t.get("lifetime_hours").and_then(Value::as_u64),
            });
        }
    }

    if let Some(errs) = root
        .get("ata_smart_error_log")
        .and_then(|l| l.get("summary"))
        .and_then(|s| s.get("table"))
        .and_then(Value::as_array)
    {
        for e in errs {
            error_logs.push(ErrorLogRecord {
                summary: e
                    .get("error_description")
                    .and_then(Value::as_str)
                    .unwrap_or("ATA error")
                    .to_string(),
                lifetime_hours: e.get("lifetime_hours").and_then(Value::as_u64),
            });
        }
    }

    Ok(ata)
}

fn parse_nvme(
    root: &Value,
    self_tests: &mut Vec<SelfTestRecord>,
    error_logs: &mut Vec<ErrorLogRecord>,
) -> Result<NvmeTelemetry, SmartParseError> {
    let mut nvme = NvmeTelemetry::default();
    if let Some(log) = root.get("nvme_smart_health_information_log") {
        nvme.critical_warning = log.get("critical_warning").and_then(Value::as_u64);
        nvme.temperature_celsius = log.get("temperature").and_then(Value::as_i64);
        nvme.available_spare_percent = log.get("available_spare").and_then(Value::as_u64);
        nvme.available_spare_threshold_percent =
            log.get("available_spare_threshold").and_then(Value::as_u64);
        nvme.percentage_used = log.get("percentage_used").and_then(Value::as_u64);
        if let Some(v) = log.get("data_units_read") {
            nvme.data_units_read =
                parse_u128_exact(v, "nvme.data_units_read")?.map(|val| RawMetric {
                    value: val,
                    unit: "512k_units",
                });
        }
        if let Some(v) = log.get("data_units_written") {
            nvme.data_units_written =
                parse_u128_exact(v, "nvme.data_units_written")?.map(|val| RawMetric {
                    value: val,
                    unit: "512k_units",
                });
        }
        nvme.power_cycles = log
            .get("power_cycles")
            .and_then(Value::as_u64)
            .map(|v| RawMetric {
                value: u128::from(v),
                unit: "cycles",
            });
        nvme.power_on_hours =
            log.get("power_on_hours")
                .and_then(Value::as_u64)
                .map(|v| RawMetric {
                    value: u128::from(v),
                    unit: "hours",
                });
        nvme.unsafe_shutdowns = log
            .get("unsafe_shutdowns")
            .and_then(Value::as_u64)
            .map(|v| RawMetric {
                value: u128::from(v),
                unit: "events",
            });
        nvme.media_and_data_integrity_errors =
            log.get("media_errors")
                .and_then(Value::as_u64)
                .map(|v| RawMetric {
                    value: u128::from(v),
                    unit: "errors",
                });
        nvme.num_err_log_entries = log.get("num_err_log_entries").and_then(Value::as_u64);
    }

    if let Some(tests) = root
        .get("nvme_self_test_log")
        .and_then(|l| l.get("table"))
        .and_then(Value::as_array)
    {
        for t in tests {
            self_tests.push(SelfTestRecord {
                description: t
                    .get("self_test_code")
                    .and_then(|x| x.get("string"))
                    .and_then(Value::as_str)
                    .unwrap_or("nvme_self_test")
                    .to_string(),
                status: t
                    .get("self_test_result")
                    .and_then(|x| x.get("string"))
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string(),
                passed: t
                    .get("self_test_result")
                    .and_then(|x| x.get("value"))
                    .and_then(Value::as_u64)
                    .map(|v| v == 0),
                lifetime_hours: t.get("power_on_hours").and_then(Value::as_u64),
            });
        }
    }

    if let Some(errs) = root
        .get("nvme_error_information_log")
        .and_then(|l| l.get("table"))
        .and_then(Value::as_array)
    {
        for e in errs {
            error_logs.push(ErrorLogRecord {
                summary: e
                    .get("status_field")
                    .and_then(|x| x.get("string"))
                    .and_then(Value::as_str)
                    .unwrap_or("NVMe error")
                    .to_string(),
                lifetime_hours: None,
            });
        }
    }

    Ok(nvme)
}

fn parse_scsi(
    root: &Value,
    self_tests: &mut Vec<SelfTestRecord>,
) -> Result<ScsiTelemetry, SmartParseError> {
    let mut scsi = ScsiTelemetry::default();
    if let Some(temp) = root
        .get("temperature")
        .and_then(|t| t.get("current"))
        .and_then(Value::as_i64)
    {
        scsi.temperature_celsius = Some(temp);
    }
    scsi.grown_defect_list_elements = root.get("scsi_grown_defect_list").and_then(Value::as_u64);
    if let Some(ec) = root.get("scsi_error_counter_log") {
        scsi.read_uncorrected_errors = ec
            .get("read")
            .and_then(|r| r.get("total_uncorrected_errors"))
            .and_then(Value::as_u64);
        scsi.write_uncorrected_errors = ec
            .get("write")
            .and_then(|w| w.get("total_uncorrected_errors"))
            .and_then(Value::as_u64);
    }
    if let Some(poh) = root
        .get("power_on_time")
        .and_then(|p| p.get("hours"))
        .and_then(Value::as_u64)
    {
        scsi.power_on_hours = Some(RawMetric {
            value: u128::from(poh),
            unit: "hours",
        });
    }
    if let Some(tests) = root.get("scsi_self_test_0").and_then(Value::as_object) {
        let status = tests
            .get("result")
            .and_then(|r| r.get("string"))
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_string();
        self_tests.push(SelfTestRecord {
            description: "scsi_self_test_0".to_string(),
            status,
            passed: None,
            lifetime_hours: None,
        });
    }
    Ok(scsi)
}

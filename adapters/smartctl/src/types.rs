//! Typed normalised `smartctl` telemetry structures.
//! Preserves raw values, original units, and protocol separation (ATA / NVMe / SCSI).

/// Protocol family reported by `smartctl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolKind {
    Ata,
    Nvme,
    Scsi,
    Unknown,
}

/// Overall telemetry outcome (never converts missing telemetry into healthy).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TelemetryOutcome {
    Available,
    Partial,
    Unavailable,
    UnsupportedBridge,
    PermissionDenied,
    CommunicationFailure,
}

/// Raw measurement preserving original unit and value without fabricated health scores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawMetric {
    pub value: u128,
    pub unit: &'static str,
}

/// Uninterpreted ATA SMART attribute entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtaVendorAttribute {
    pub id: u64,
    pub name: String,
    pub value: Option<u64>,
    pub worst: Option<u64>,
    pub thresh: Option<u64>,
    pub when_failed: Option<String>,
    pub raw_value: Option<u64>,
    pub raw_string: Option<String>,
}

/// ATA/SATA-specific telemetry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtaTelemetry {
    pub reallocated_sectors: Option<RawMetric>,
    pub pending_sectors: Option<RawMetric>,
    pub uncorrectable_sectors: Option<RawMetric>,
    pub interface_crc_errors: Option<RawMetric>,
    pub power_on_hours: Option<RawMetric>,
    pub power_cycles: Option<RawMetric>,
    pub temperature_celsius: Option<i64>,
    pub vendor_attributes: Vec<AtaVendorAttribute>,
}

/// NVMe-specific telemetry (distinct from ATA).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NvmeTelemetry {
    pub critical_warning: Option<u64>,
    pub temperature_celsius: Option<i64>,
    pub available_spare_percent: Option<u64>,
    pub available_spare_threshold_percent: Option<u64>,
    pub percentage_used: Option<u64>,
    pub data_units_read: Option<RawMetric>,
    pub data_units_written: Option<RawMetric>,
    pub power_cycles: Option<RawMetric>,
    pub power_on_hours: Option<RawMetric>,
    pub unsafe_shutdowns: Option<RawMetric>,
    pub media_and_data_integrity_errors: Option<RawMetric>,
    pub num_err_log_entries: Option<u64>,
}

/// SCSI/SAS-specific telemetry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScsiTelemetry {
    pub temperature_celsius: Option<i64>,
    pub grown_defect_list_elements: Option<u64>,
    pub read_uncorrected_errors: Option<u64>,
    pub write_uncorrected_errors: Option<u64>,
    pub power_on_hours: Option<RawMetric>,
}

/// Protocol-separated telemetry payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolTelemetry {
    Ata(AtaTelemetry),
    Nvme(NvmeTelemetry),
    Scsi(ScsiTelemetry),
    None,
}

/// Normalised SMART self-test record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfTestRecord {
    pub description: String,
    pub status: String,
    pub passed: Option<bool>,
    pub lifetime_hours: Option<u64>,
}

/// Normalised SMART error log record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorLogRecord {
    pub summary: String,
    pub lifetime_hours: Option<u64>,
}

/// Complete normalised `smartctl` report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SmartReport {
    pub json_format_version: Vec<u64>,
    pub exit_flags: crate::exit_status::ExitStatusFlags,
    pub outcome: TelemetryOutcome,
    pub protocol: ProtocolKind,
    pub model_name: Option<String>,
    pub firmware_version: Option<String>,
    pub capacity_bytes: Option<u64>,
    pub rotation_rate_rpm: Option<u64>,
    pub smart_passed: Option<bool>,
    pub telemetry: ProtocolTelemetry,
    pub self_tests: Vec<SelfTestRecord>,
    pub error_logs: Vec<ErrorLogRecord>,
    pub messages: Vec<String>,
}

//! Offline `smartctl --json` parser and normalisation adapter (`FS-010`).
//! Never executes `smartctl`, never probes physical drives, and never fabricates wear estimates.

pub mod exit_status;
pub mod parser;
pub mod types;

pub use exit_status::ExitStatusFlags;
pub use parser::{SmartParseError, parse_smartctl_json};
pub use types::{
    AtaTelemetry, AtaVendorAttribute, ErrorLogRecord, NvmeTelemetry, ProtocolKind,
    ProtocolTelemetry, RawMetric, ScsiTelemetry, SelfTestRecord, SmartReport, TelemetryOutcome,
};

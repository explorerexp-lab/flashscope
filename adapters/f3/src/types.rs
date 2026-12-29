//! Typed `f3write` and `f3read` output models and outcome classifications.

/// Distinct verification outcome (a 0 exit code never implies success on its own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum F3Outcome {
    VerifiedScope,
    CapacityMismatch,
    HardwareCorruption,
    MissingPayload,
    IncompleteCoverage,
    InsufficientEvidence,
}

/// Byte count parsed with its original unit string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct F3ByteMeasure {
    pub bytes: u64,
    pub sectors: Option<u64>,
    pub raw_text: String,
}

/// Parsed `f3write` execution summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct F3WriteReport {
    pub engine_version: Option<String>,
    pub files_expected: Option<u64>,
    pub files_created: Vec<String>,
    pub free_space_bytes: Option<u64>,
    pub bytes_written: u64,
    pub average_speed_bytes_per_sec: Option<u64>,
    pub write_errors: u64,
    pub interrupted: bool,
    pub incomplete: bool,
    pub exit_code: i32,
}

/// Parsed `f3read` execution summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct F3ReadReport {
    pub engine_version: Option<String>,
    pub files_expected: Option<u64>,
    pub files_processed: u64,
    pub data_ok: F3ByteMeasure,
    pub data_lost: F3ByteMeasure,
    pub corrupted: F3ByteMeasure,
    pub slightly_changed: F3ByteMeasure,
    pub overwritten: F3ByteMeasure,
    pub missing_files: Vec<String>,
    pub read_errors: u64,
    pub average_speed_bytes_per_sec: Option<u64>,
    pub interrupted: bool,
    pub incomplete: bool,
    pub exit_code: i32,
    pub outcome: F3Outcome,
}

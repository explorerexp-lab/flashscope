//! `smartctl(8)` exit status bitmask decoder.
//! Supports simultaneous flags; never collapses distinct failure modes into a single boolean.

/// Decoded `smartctl` exit status bitmask (bits 0..=7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExitStatusFlags {
    pub raw_code: i32,
    pub cli_parse_error: bool,         // bit 0 (0x01)
    pub device_open_failed: bool,      // bit 1 (0x02)
    pub smart_command_failed: bool,    // bit 2 (0x04)
    pub disk_failing: bool,            // bit 3 (0x08)
    pub prefail_below_threshold: bool, // bit 4 (0x10)
    pub past_threshold_exceeded: bool, // bit 5 (0x20)
    pub error_log_non_empty: bool,     // bit 6 (0x40)
    pub self_test_errors: bool,        // bit 7 (0x80)
    pub unknown_high_bits: bool,
}

impl ExitStatusFlags {
    /// Decode a `smartctl` process exit code into simultaneous bitmask flags.
    pub fn from_exit_code(code: i32) -> Self {
        let bits = code as u32;
        Self {
            raw_code: code,
            cli_parse_error: (bits & 0x01) != 0,
            device_open_failed: (bits & 0x02) != 0,
            smart_command_failed: (bits & 0x04) != 0,
            disk_failing: (bits & 0x08) != 0,
            prefail_below_threshold: (bits & 0x10) != 0,
            past_threshold_exceeded: (bits & 0x20) != 0,
            error_log_non_empty: (bits & 0x40) != 0,
            self_test_errors: (bits & 0x80) != 0,
            unknown_high_bits: code < 0 || (bits & !0xFF) != 0,
        }
    }

    pub fn has_invocation_or_io_error(&self) -> bool {
        self.cli_parse_error
            || self.device_open_failed
            || self.smart_command_failed
            || self.unknown_high_bits
    }

    pub fn has_health_warning(&self) -> bool {
        self.disk_failing
            || self.prefail_below_threshold
            || self.past_threshold_exceeded
            || self.error_log_non_empty
            || self.self_test_errors
    }
}

//! Deterministic offline tests for `flashscope-adapter-smartctl` (`FS-010`).
//! Uses synthetic JSON fixtures exclusively; never executes `smartctl`.

use flashscope_adapter_smartctl::{
    ExitStatusFlags, ProtocolKind, ProtocolTelemetry, SmartParseError, TelemetryOutcome,
    parse_smartctl_json,
};

const ATA_HDD_JSON: &str = r#"{
  "json_format_version": [1, 0],
  "device": { "protocol": "ATA" },
  "model_name": "SYNTH-HDD-4TB",
  "firmware_version": "SN01",
  "user_capacity": { "bytes": 4000787030016 },
  "rotation_rate": 5400,
  "smart_status": { "passed": true },
  "temperature": { "current": 34 },
  "power_on_time": { "hours": 12450 },
  "power_cycle_count": 320,
  "ata_smart_attributes": {
    "table": [
      { "id": 5, "name": "Reallocated_Sector_Ct", "value": 100, "worst": 100, "thresh": 10, "raw": { "value": 0, "string": "0" } },
      { "id": 197, "name": "Current_Pending_Sector", "value": 100, "worst": 100, "thresh": 0, "raw": { "value": 2, "string": "2" } },
      { "id": 198, "name": "Offline_Uncorrectable", "value": 100, "worst": 100, "thresh": 0, "raw": { "value": 1, "string": "1" } },
      { "id": 199, "name": "UDMA_CRC_Error_Count", "value": 200, "worst": 200, "thresh": 0, "raw": { "value": 3, "string": "3" } },
      { "id": 241, "name": "Total_LBAs_Written", "value": 100, "worst": 100, "thresh": 0, "raw": { "value": 9876543210, "string": "9876543210" } }
    ]
  },
  "ata_smart_self_test_log": {
    "standard": {
      "table": [
        { "type": { "string": "Short offline" }, "status": { "string": "Completed without error", "passed": true }, "lifetime_hours": 12400 }
      ]
    }
  },
  "ata_smart_error_log": {
    "summary": {
      "table": [
        { "error_description": "UNC at LBA 1024", "lifetime_hours": 12390 }
      ]
    }
  }
}"#;

const NVME_JSON: &str = r#"{
  "json_format_version": [1, 0],
  "device": { "protocol": "NVMe" },
  "model_name": "SYNTH-NVME-1TB",
  "firmware_version": "NV02",
  "user_capacity": { "bytes": 1000204886016 },
  "smart_status": { "passed": true },
  "nvme_smart_health_information_log": {
    "critical_warning": 0,
    "temperature": 41,
    "available_spare": 100,
    "available_spare_threshold": 10,
    "percentage_used": 3,
    "data_units_read": 123456789,
    "data_units_written": 98765432,
    "power_cycles": 450,
    "power_on_hours": 800,
    "unsafe_shutdowns": 12,
    "media_errors": 0,
    "num_err_log_entries": 1
  },
  "nvme_self_test_log": {
    "table": [
      { "self_test_code": { "string": "Short" }, "self_test_result": { "value": 0, "string": "Operation completed without error" }, "power_on_hours": 790 }
    ]
  },
  "nvme_error_information_log": {
    "table": [
      { "status_field": { "string": "Invalid Field in Command" } }
    ]
  }
}"#;

const SCSI_JSON: &str = r#"{
  "json_format_version": [1, 0],
  "device": { "protocol": "SCSI" },
  "model_name": "SYNTH-SAS-2TB",
  "smart_status": { "passed": true },
  "temperature": { "current": 37 },
  "power_on_time": { "hours": 5000 },
  "scsi_grown_defect_list": 4,
  "scsi_error_counter_log": {
    "read": { "total_uncorrected_errors": 0 },
    "write": { "total_uncorrected_errors": 1 }
  },
  "scsi_self_test_0": {
    "result": { "string": "Completed without error" }
  }
}"#;

#[test]
fn t01_ata_hdd_full_parse() {
    let r = parse_smartctl_json(ATA_HDD_JSON, 0).unwrap();
    assert_eq!(r.protocol, ProtocolKind::Ata);
    assert_eq!(r.outcome, TelemetryOutcome::Available);
    assert_eq!(r.rotation_rate_rpm, Some(5400));
    assert_eq!(r.capacity_bytes, Some(4_000_787_030_016));
    assert_eq!(r.self_tests.len(), 1);
    assert_eq!(r.error_logs.len(), 1);
    let ProtocolTelemetry::Ata(ata) = r.telemetry else {
        panic!("expected ATA");
    };
    assert_eq!(ata.reallocated_sectors.unwrap().value, 0);
    assert_eq!(ata.pending_sectors.unwrap().value, 2);
    assert_eq!(ata.uncorrectable_sectors.unwrap().value, 1);
    assert_eq!(ata.interface_crc_errors.unwrap().value, 3);
}

#[test]
fn t02_sata_ssd_zero_rotation_rate() {
    let json = ATA_HDD_JSON
        .replace("5400", "0")
        .replace("SYNTH-HDD-4TB", "SYNTH-SSD-1TB");
    let r = parse_smartctl_json(&json, 0).unwrap();
    assert_eq!(r.rotation_rate_rpm, Some(0));
    assert_eq!(r.model_name.as_deref(), Some("SYNTH-SSD-1TB"));
}

#[test]
fn t03_nvme_ssd_full_parse() {
    let r = parse_smartctl_json(NVME_JSON, 0).unwrap();
    assert_eq!(r.protocol, ProtocolKind::Nvme);
    let ProtocolTelemetry::Nvme(nvme) = r.telemetry else {
        panic!("expected NVMe");
    };
    assert_eq!(nvme.available_spare_percent, Some(100));
    assert_eq!(nvme.percentage_used, Some(3));
    assert_eq!(nvme.unsafe_shutdowns.unwrap().value, 12);
    assert_eq!(nvme.data_units_read.unwrap().unit, "512k_units");
}

#[test]
fn t04_scsi_storage_parse() {
    let r = parse_smartctl_json(SCSI_JSON, 0).unwrap();
    assert_eq!(r.protocol, ProtocolKind::Scsi);
    let ProtocolTelemetry::Scsi(scsi) = r.telemetry else {
        panic!("expected SCSI");
    };
    assert_eq!(scsi.grown_defect_list_elements, Some(4));
    assert_eq!(scsi.write_uncorrected_errors, Some(1));
}

#[test]
fn t05_external_usb_sata_ssd_via_sat() {
    let r = parse_smartctl_json(ATA_HDD_JSON, 0).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::Available);
}

#[test]
fn t06_unsupported_usb_bridge_message() {
    let json = r#"{
      "json_format_version": [1, 0],
      "smartctl": { "messages": [{ "string": "Unknown USB bridge [0x1234:0x5678], please specify device type with -d" }] }
    }"#;
    let r = parse_smartctl_json(json, 2).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::UnsupportedBridge);
    assert!(r.exit_flags.device_open_failed);
}

#[test]
fn t07_smart_unavailable_never_healthy() {
    let json = r#"{
      "json_format_version": [1, 0],
      "smartctl": { "messages": [{ "string": "SMART support is: Unavailable - device lacks SMART capability." }] }
    }"#;
    let r = parse_smartctl_json(json, 4).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::Unavailable);
    assert_eq!(r.smart_passed, None);
}

#[test]
fn t08_permission_denied_classified() {
    let json = r#"{
      "json_format_version": [1, 0],
      "smartctl": { "messages": [{ "string": "/dev/nvme0n1: Permission denied" }] }
    }"#;
    let r = parse_smartctl_json(json, 2).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::PermissionDenied);
}

#[test]
fn t09_device_communication_failure() {
    let json = r#"{ "json_format_version": [1, 0] }"#;
    let r = parse_smartctl_json(json, 6).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::CommunicationFailure);
    assert!(r.exit_flags.device_open_failed);
    assert!(r.exit_flags.smart_command_failed);
}

#[test]
fn t10_partial_telemetry_on_command_failure() {
    let r = parse_smartctl_json(ATA_HDD_JSON, 4).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::Partial);
    assert!(r.exit_flags.smart_command_failed);
}

#[test]
fn t11_unknown_vendor_attributes_preserved_raw() {
    let json = r#"{
      "json_format_version": [1, 0],
      "device": { "protocol": "ATA" },
      "ata_smart_attributes": {
        "table": [
          { "id": 231, "name": "Unknown_Vendor_Attr", "value": 98, "worst": 98, "thresh": 10, "raw": { "value": 42, "string": "42 (10 20)" } }
        ]
      }
    }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    let ProtocolTelemetry::Ata(ata) = r.telemetry else {
        panic!("expected ATA");
    };
    assert_eq!(ata.vendor_attributes[0].id, 231);
    assert_eq!(ata.vendor_attributes[0].raw_value, Some(42));
    assert_eq!(
        ata.vendor_attributes[0].raw_string.as_deref(),
        Some("42 (10 20)")
    );
}

#[test]
fn t12_exit_bitmask_simultaneous_flags() {
    let flags = ExitStatusFlags::from_exit_code(0b1100_1100);
    assert!(!flags.cli_parse_error);
    assert!(!flags.device_open_failed);
    assert!(flags.smart_command_failed);
    assert!(flags.disk_failing);
    assert!(flags.error_log_non_empty);
    assert!(flags.self_test_errors);
    assert!(flags.has_invocation_or_io_error());
    assert!(flags.has_health_warning());
}

#[test]
fn t13_exit_bitmask_all_8_bits() {
    let flags = ExitStatusFlags::from_exit_code(255);
    assert!(flags.cli_parse_error);
    assert!(flags.device_open_failed);
    assert!(flags.smart_command_failed);
    assert!(flags.disk_failing);
    assert!(flags.prefail_below_threshold);
    assert!(flags.past_threshold_exceeded);
    assert!(flags.error_log_non_empty);
    assert!(flags.self_test_errors);
    assert!(!flags.unknown_high_bits);
}

#[test]
fn t14_exit_bitmask_negative_or_high_bits() {
    assert!(ExitStatusFlags::from_exit_code(-1).unknown_high_bits);
    assert!(ExitStatusFlags::from_exit_code(256).unknown_high_bits);
}

#[test]
fn t15_large_u64_and_u128_precision_preserved() {
    let json = r#"{
      "json_format_version": [1, 0],
      "device": { "protocol": "NVMe" },
      "user_capacity": { "bytes": "18446744073709551615" },
      "nvme_smart_health_information_log": {
        "data_units_written": "340282366920938463463374607431768211455"
      }
    }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    assert_eq!(r.capacity_bytes, Some(u64::MAX));
    let ProtocolTelemetry::Nvme(nvme) = r.telemetry else {
        panic!("expected NVMe");
    };
    assert_eq!(nvme.data_units_written.unwrap().value, u128::MAX);
}

#[test]
fn t16_invalid_json_rejected() {
    assert!(matches!(
        parse_smartctl_json("{truncated", 0),
        Err(SmartParseError::InvalidJson(_))
    ));
}

#[test]
fn t17_missing_format_version_rejected() {
    assert_eq!(
        parse_smartctl_json(r#"{ "model_name": "X" }"#, 0),
        Err(SmartParseError::MissingFormatVersion)
    );
}

#[test]
fn t18_unsupported_format_version_rejected() {
    assert_eq!(
        parse_smartctl_json(r#"{ "json_format_version": [2, 0] }"#, 0),
        Err(SmartParseError::UnsupportedFormatVersion(vec![2, 0]))
    );
}

#[test]
fn t19_invalid_integer_type_rejected() {
    let json = r#"{ "json_format_version": [1, 0], "user_capacity": { "bytes": "not_num" } }"#;
    assert_eq!(
        parse_smartctl_json(json, 0),
        Err(SmartParseError::IntegerPrecisionOrType(
            "user_capacity.bytes"
        ))
    );
}

#[test]
fn t20_smart_status_failing_preserved() {
    let json = NVME_JSON.replace(r#""passed": true"#, r#""passed": false"#);
    let r = parse_smartctl_json(&json, 8).unwrap();
    assert_eq!(r.smart_passed, Some(false));
    assert!(r.exit_flags.disk_failing);
}

#[test]
fn t21_nvme_critical_warning_nonzero() {
    let json = NVME_JSON.replace(r#""critical_warning": 0"#, r#""critical_warning": 5"#);
    let r = parse_smartctl_json(&json, 0).unwrap();
    let ProtocolTelemetry::Nvme(nvme) = r.telemetry else {
        panic!("expected NVMe");
    };
    assert_eq!(nvme.critical_warning, Some(5));
}

#[test]
fn t22_nvme_media_errors_preserved() {
    let json = NVME_JSON.replace(r#""media_errors": 0"#, r#""media_errors": 17"#);
    let r = parse_smartctl_json(&json, 0).unwrap();
    let ProtocolTelemetry::Nvme(nvme) = r.telemetry else {
        panic!("expected NVMe");
    };
    assert_eq!(nvme.media_and_data_integrity_errors.unwrap().value, 17);
}

#[test]
fn t23_ata_when_failed_preserved() {
    let json = r#"{
      "json_format_version": [1, 0],
      "device": { "protocol": "ATA" },
      "ata_smart_attributes": {
        "table": [
          { "id": 5, "name": "Reallocated_Sector_Ct", "value": 1, "worst": 1, "thresh": 10, "when_failed": "now", "raw": { "value": 500, "string": "500" } }
        ]
      }
    }"#;
    let r = parse_smartctl_json(json, 24).unwrap();
    assert!(r.exit_flags.disk_failing);
    assert!(r.exit_flags.prefail_below_threshold);
    let ProtocolTelemetry::Ata(ata) = r.telemetry else {
        panic!("expected ATA");
    };
    assert_eq!(ata.vendor_attributes[0].when_failed.as_deref(), Some("now"));
}

#[test]
fn t24_protocol_inferred_when_device_protocol_absent() {
    let json = r#"{
      "json_format_version": [1, 0],
      "nvme_smart_health_information_log": { "temperature": 39 }
    }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    assert_eq!(r.protocol, ProtocolKind::Nvme);
}

#[test]
fn t25_protocol_unknown_when_no_protocol_sections() {
    let json = r#"{ "json_format_version": [1, 0], "model_name": "SYNTH-GENERIC" }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    assert_eq!(r.protocol, ProtocolKind::Unknown);
    assert_eq!(r.outcome, TelemetryOutcome::Unavailable);
    assert_eq!(r.telemetry, ProtocolTelemetry::None);
}

#[test]
fn t26_negative_temperature_celsius_supported() {
    let json = ATA_HDD_JSON.replace(r#""current": 34"#, r#""current": -5"#);
    let r = parse_smartctl_json(&json, 0).unwrap();
    let ProtocolTelemetry::Ata(ata) = r.telemetry else {
        panic!("expected ATA");
    };
    assert_eq!(ata.temperature_celsius, Some(-5));
}

#[test]
fn t27_ata_raw_value_as_string_parsed() {
    let json = r#"{
      "json_format_version": [1, 0],
      "device": { "protocol": "ATA" },
      "ata_smart_attributes": {
        "table": [
          { "id": 5, "name": "Reallocated_Sector_Ct", "raw": { "value": "12345", "string": "12345" } }
        ]
      }
    }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    let ProtocolTelemetry::Ata(ata) = r.telemetry else {
        panic!("expected ATA");
    };
    assert_eq!(ata.reallocated_sectors.unwrap().value, 12345);
}

#[test]
fn t28_smart_disabled_message_classified_unavailable() {
    let json = r#"{
      "json_format_version": [1, 0],
      "smartctl": { "messages": [{ "string": "SMART support is: Disabled" }] }
    }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    assert_eq!(r.outcome, TelemetryOutcome::Unavailable);
}

#[test]
fn t29_cli_parse_error_with_telemetry_is_partial() {
    let r = parse_smartctl_json(NVME_JSON, 1).unwrap();
    assert!(r.exit_flags.cli_parse_error);
    assert_eq!(r.outcome, TelemetryOutcome::Partial);
}

#[test]
fn t30_empty_messages_and_logs_handled_cleanly() {
    let json = r#"{ "json_format_version": [1, 0], "device": { "protocol": "SCSI" }, "scsi_grown_defect_list": 0 }"#;
    let r = parse_smartctl_json(json, 0).unwrap();
    assert!(r.self_tests.is_empty());
    assert!(r.error_logs.is_empty());
    assert!(r.messages.is_empty());
}
